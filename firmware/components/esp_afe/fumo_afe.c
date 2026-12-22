#include "fumo_afe.h"

#include <stdlib.h>
#include <string.h>

#include "esp_afe_config.h"
#include "esp_afe_sr_iface.h"
#include "esp_afe_sr_models.h"
#include "esp_log.h"

static const char *TAG = "fumo_afe";

static const esp_afe_sr_iface_t *s_handle;
static esp_afe_sr_data_t *s_data;
static int s_feed_size;
static int s_feed_nch;
static int16_t *s_feed_buf;

int fumo_afe_init(void)
{
    if (s_data) {
        return 0;
    }

    afe_config_t *cfg = afe_config_init("MR", NULL, AFE_TYPE_FD, AFE_MODE_HIGH_PERF);
    if (!cfg) {
        ESP_LOGE(TAG, "afe_config_init failed");
        return -1;
    }
    cfg->aec_init = true;
    cfg->se_init = false;
    cfg->ns_init = true;
    cfg->vad_init = true;
    cfg->wakenet_init = false;
    cfg->agc_init = false;
    cfg->afe_perferred_core = 1;
    cfg->afe_perferred_priority = 5;
    cfg->memory_alloc_mode = AFE_MEMORY_ALLOC_MORE_PSRAM;

    s_handle = esp_afe_handle_from_config(cfg);
    if (!s_handle) {
        ESP_LOGE(TAG, "esp_afe_handle_from_config failed");
        afe_config_free(cfg);
        return -1;
    }
    s_data = s_handle->create_from_config(cfg);
    afe_config_free(cfg);
    if (!s_data) {
        ESP_LOGE(TAG, "afe create failed");
        s_handle = NULL;
        return -1;
    }

    s_feed_size = s_handle->get_feed_chunksize(s_data);
    s_feed_nch = s_handle->get_feed_channel_num(s_data);
    s_feed_buf = calloc((size_t)s_feed_size * (size_t)s_feed_nch, sizeof(int16_t));
    if (!s_feed_buf) {
        ESP_LOGE(TAG, "feed buffer alloc failed");
        fumo_afe_destroy();
        return -1;
    }
    ESP_LOGI(TAG, "ready feed=%d nch=%d fetch=%d", s_feed_size, s_feed_nch,
             s_handle->get_fetch_chunksize(s_data));
    return 0;
}

int fumo_afe_feed_size(void)
{
    return s_feed_size;
}

int fumo_afe_feed(const int16_t *mic, const int16_t *reference, int samples)
{
    if (!s_handle || !s_data || !mic || !reference || samples != s_feed_size) {
        return -1;
    }
    for (int i = 0; i < samples; ++i) {
        s_feed_buf[i * s_feed_nch] = mic[i];
        if (s_feed_nch > 1) {
            s_feed_buf[i * s_feed_nch + 1] = reference[i];
        }
    }
    s_handle->feed(s_data, s_feed_buf);
    return 0;
}

int fumo_afe_fetch(int16_t *output, int capacity, int *samples, int *vad_state, int timeout_ms)
{
    if (!s_handle || !s_data || !output || !samples || !vad_state) {
        return -1;
    }
    afe_fetch_result_t *result;
    if (timeout_ms < 0) {
        result = s_handle->fetch(s_data);
    } else {
        result = s_handle->fetch_with_delay(s_data, pdMS_TO_TICKS(timeout_ms));
    }
    if (!result || result->ret_value == ESP_FAIL) {
        *samples = 0;
        *vad_state = 0;
        return -1;
    }
    int count = result->data_size / (int)sizeof(int16_t);
    if (count > capacity) {
        count = capacity;
    }
    memcpy(output, result->data, (size_t)count * sizeof(int16_t));
    *samples = count;
    *vad_state = result->vad_state == VAD_SPEECH ? 1 : 0;
    return 0;
}

void fumo_afe_destroy(void)
{
    if (s_handle && s_data) {
        s_handle->destroy(s_data);
    }
    free(s_feed_buf);
    s_handle = NULL;
    s_data = NULL;
    s_feed_buf = NULL;
    s_feed_size = 0;
    s_feed_nch = 0;
}
