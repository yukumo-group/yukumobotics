// Streaming microWakeWord detector for ESP-IDF.
// Feature scaling and sliding-window logic follow ESPHome micro_wake_word
// (Apache-2.0) and the TensorFlow microfrontend defaults used in training.

#include "mww.h"

#include <algorithm>
#include <cstdint>
#include <cstring>
#include <new>
#include <vector>

#include "esp_heap_caps.h"
#include "esp_log.h"
#include "tensorflow/lite/experimental/microfrontend/lib/frontend.h"
#include "tensorflow/lite/experimental/microfrontend/lib/frontend_util.h"
#include "tensorflow/lite/micro/micro_interpreter.h"
#include "tensorflow/lite/micro/micro_mutable_op_resolver.h"
#include "tensorflow/lite/micro/micro_resource_variable.h"
#include "tensorflow/lite/schema/schema_generated.h"

namespace {

constexpr char TAG[] = "mww";
constexpr int kSampleRate = 16000;
constexpr uint8_t kFeatureSize = 40;
constexpr uint8_t kFeatureDurationMs = 30;
constexpr uint8_t kFeatureStepMs = 10;
constexpr int kMinSlicesBeforeDetection = 100;
constexpr size_t kVariableArenaSize = 1024;
constexpr size_t kDefaultTensorArenaSize = 32 * 1024;

struct FrontendConfig frontend_config;
struct FrontendState frontend_state;
bool frontend_ready = false;

const tflite::Model *model = nullptr;
tflite::MicroMutableOpResolver<20> resolver;
uint8_t *tensor_arena = nullptr;
uint8_t *var_arena = nullptr;
tflite::MicroAllocator *allocator = nullptr;
tflite::MicroResourceVariables *resource_variables = nullptr;
tflite::MicroInterpreter *interpreter = nullptr;

uint8_t probability_cutoff = 247;
size_t sliding_window_size = 5;
std::vector<uint8_t> recent_probabilities;
size_t last_n_index = 0;
uint8_t current_stride_step = 0;
int ignore_windows = -kMinSlicesBeforeDetection;
uint8_t last_average = 0;
uint8_t last_probability = 0;
bool detected_flag = false;

void *psram_alloc(size_t size) {
    void *ptr = heap_caps_aligned_alloc(16, size, MALLOC_CAP_SPIRAM | MALLOC_CAP_8BIT);
    if (ptr == nullptr) {
        ptr = heap_caps_aligned_alloc(16, size, MALLOC_CAP_8BIT);
    }
    return ptr;
}

bool register_ops() {
    return resolver.AddCallOnce() == kTfLiteOk && resolver.AddVarHandle() == kTfLiteOk &&
           resolver.AddReshape() == kTfLiteOk && resolver.AddReadVariable() == kTfLiteOk &&
           resolver.AddStridedSlice() == kTfLiteOk && resolver.AddConcatenation() == kTfLiteOk &&
           resolver.AddAssignVariable() == kTfLiteOk && resolver.AddConv2D() == kTfLiteOk &&
           resolver.AddMul() == kTfLiteOk && resolver.AddAdd() == kTfLiteOk &&
           resolver.AddMean() == kTfLiteOk && resolver.AddFullyConnected() == kTfLiteOk &&
           resolver.AddLogistic() == kTfLiteOk && resolver.AddQuantize() == kTfLiteOk &&
           resolver.AddDepthwiseConv2D() == kTfLiteOk &&
           resolver.AddAveragePool2D() == kTfLiteOk && resolver.AddMaxPool2D() == kTfLiteOk &&
           resolver.AddPad() == kTfLiteOk && resolver.AddPack() == kTfLiteOk &&
           resolver.AddSplitV() == kTfLiteOk;
}

bool generate_features(const int16_t *audio, size_t samples_available, int8_t features[kFeatureSize],
                       size_t *processed_samples) {
    *processed_samples = 0;
    FrontendOutput output =
        FrontendProcessSamples(&frontend_state, audio, samples_available, processed_samples);
    if (output.size == 0) {
        return false;
    }

    for (size_t i = 0; i < output.size; ++i) {
        constexpr int32_t value_scale = 256;
        constexpr int32_t value_div = 666;
        int32_t value = ((output.values[i] * value_scale) + (value_div / 2)) / value_div;
        value += INT8_MIN;
        value = std::clamp(value, static_cast<int32_t>(INT8_MIN), static_cast<int32_t>(INT8_MAX));
        features[i] = static_cast<int8_t>(value);
    }
    return true;
}

bool streaming_inference(const int8_t features[kFeatureSize]) {
    TfLiteTensor *input = interpreter->input(0);
    uint8_t stride = input->dims->data[1];
    current_stride_step = current_stride_step % stride;
    std::memcpy(tflite::GetTensorData<int8_t>(input) + kFeatureSize * current_stride_step, features,
                kFeatureSize);
    ++current_stride_step;

    if (current_stride_step >= stride) {
        if (interpreter->Invoke() != kTfLiteOk) {
            ESP_LOGW(TAG, "Invoke failed");
            return false;
        }
        last_n_index = (last_n_index + 1) % sliding_window_size;
        last_probability = interpreter->output(0)->data.uint8[0];
        recent_probabilities[last_n_index] = last_probability;
        if (recent_probabilities[last_n_index] < probability_cutoff) {
            ignore_windows = std::min(ignore_windows + 1, 0);
        }
    }
    return true;
}

bool sliding_window_detected() {
    if (ignore_windows < 0) {
        return false;
    }
    uint32_t sum = 0;
    for (uint8_t prob : recent_probabilities) {
        sum += prob;
    }
    last_average = static_cast<uint8_t>(sum / sliding_window_size);
    return sum > static_cast<uint32_t>(probability_cutoff) * sliding_window_size;
}

void reset_probabilities() {
    std::fill(recent_probabilities.begin(), recent_probabilities.end(), 0);
    ignore_windows = -kMinSlicesBeforeDetection;
}

}  // namespace

extern "C" int mww_init(const uint8_t *model_data, size_t model_len, uint8_t cutoff,
                        size_t window_size) {
    if (model_data == nullptr || model_len == 0 || window_size == 0) {
        return -1;
    }

    FrontendFillConfigWithDefaults(&frontend_config);
    frontend_config.window.size_ms = kFeatureDurationMs;
    frontend_config.window.step_size_ms = kFeatureStepMs;
    frontend_config.filterbank.num_channels = kFeatureSize;
    frontend_config.filterbank.lower_band_limit = 125.0f;
    frontend_config.filterbank.upper_band_limit = 7500.0f;
    frontend_config.noise_reduction.smoothing_bits = 10;
    frontend_config.noise_reduction.even_smoothing = 0.025f;
    frontend_config.noise_reduction.odd_smoothing = 0.06f;
    frontend_config.noise_reduction.min_signal_remaining = 0.05f;
    frontend_config.pcan_gain_control.enable_pcan = true;
    frontend_config.pcan_gain_control.strength = 0.95f;
    frontend_config.pcan_gain_control.offset = 80.0f;
    frontend_config.pcan_gain_control.gain_bits = 21;
    frontend_config.log_scale.enable_log = true;
    frontend_config.log_scale.scale_shift = 6;

    if (!FrontendPopulateState(&frontend_config, &frontend_state, kSampleRate)) {
        ESP_LOGE(TAG, "FrontendPopulateState failed");
        return -2;
    }
    frontend_ready = true;

    model = tflite::GetModel(model_data);
    if (model->version() != TFLITE_SCHEMA_VERSION) {
        ESP_LOGE(TAG, "Unsupported TFLite schema");
        return -3;
    }
    if (!register_ops()) {
        ESP_LOGE(TAG, "Failed to register TFLite ops");
        return -4;
    }

    var_arena = static_cast<uint8_t *>(psram_alloc(kVariableArenaSize));
    tensor_arena = static_cast<uint8_t *>(psram_alloc(kDefaultTensorArenaSize));
    if (var_arena == nullptr || tensor_arena == nullptr) {
        ESP_LOGE(TAG, "Arena allocation failed");
        return -5;
    }

    allocator = tflite::MicroAllocator::Create(var_arena, kVariableArenaSize);
    resource_variables = tflite::MicroResourceVariables::Create(allocator, 20);
    interpreter = new (std::nothrow)
        tflite::MicroInterpreter(model, resolver, tensor_arena, kDefaultTensorArenaSize,
                                 resource_variables);
    if (interpreter == nullptr || interpreter->AllocateTensors() != kTfLiteOk) {
        ESP_LOGE(TAG, "AllocateTensors failed");
        return -6;
    }

    TfLiteTensor *input = interpreter->input(0);
    TfLiteTensor *output = interpreter->output(0);
    if (input->dims->size != 3 || input->dims->data[0] != 1 || input->dims->data[2] != kFeatureSize ||
        input->type != kTfLiteInt8) {
        ESP_LOGE(TAG, "Unexpected input tensor");
        return -7;
    }
    if (output->dims->size != 2 || output->dims->data[0] != 1 || output->dims->data[1] != 1 ||
        output->type != kTfLiteUInt8) {
        ESP_LOGE(TAG, "Unexpected output tensor");
        return -8;
    }

    probability_cutoff = cutoff;
    sliding_window_size = window_size;
    recent_probabilities.assign(sliding_window_size, 0);
    reset_probabilities();
    ESP_LOGI(TAG, "ready cutoff=%u window=%u arena=%u", probability_cutoff,
             static_cast<unsigned>(sliding_window_size),
             static_cast<unsigned>(interpreter->arena_used_bytes()));
    return 0;
}

extern "C" bool mww_process(const int16_t *pcm, size_t sample_count) {
    detected_flag = false;
    if (!frontend_ready || interpreter == nullptr || pcm == nullptr) {
        return false;
    }

    size_t offset = 0;
    int8_t features[kFeatureSize];
    while (offset < sample_count) {
        size_t processed = 0;
        bool generated =
            generate_features(pcm + offset, sample_count - offset, features, &processed);
        if (processed == 0) {
            break;
        }
        offset += processed;
        if (!generated) {
            continue;
        }
        if (!streaming_inference(features)) {
            break;
        }
        if (sliding_window_detected()) {
            detected_flag = true;
            reset_probabilities();
            break;
        }
    }
    return detected_flag;
}

extern "C" uint8_t mww_last_average_probability(void) {
    return last_average;
}

extern "C" uint8_t mww_last_probability(void) {
    return last_probability;
}
