#pragma once

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

/// Initialize the fumofumo streaming detector.
/// `probability_cutoff` is 0-255 (microWakeWord quantized probability).
/// Returns 0 on success.
int mww_init(const uint8_t *model, size_t model_len, uint8_t probability_cutoff,
             size_t sliding_window_size);

/// Feed 16 kHz mono PCM16 samples. Returns true if a new wake detection fired.
bool mww_process(const int16_t *pcm, size_t sample_count);

/// Last sliding-window average probability, 0-255.
uint8_t mww_last_average_probability(void);

/// Last raw model probability, 0-255.
uint8_t mww_last_probability(void);

#ifdef __cplusplus
}
#endif
