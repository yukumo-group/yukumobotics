#pragma once

#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

/// 初始化单麦 + 播放参考的 AFE。成功返回 0。
int fumo_afe_init(void);

/// 每次 feed 需要的单通道采样点数。
int fumo_afe_feed_size(void);

/// 交错写入麦克风和参考 PCM。samples 必须等于 feed_size。
int fumo_afe_feed(const int16_t *mic, const int16_t *reference, int samples);

/// 取出一块消回声 PCM。vad_state: 0 静音，1 说话。timeout_ms < 0 表示一直等。
int fumo_afe_fetch(int16_t *output, int capacity, int *samples, int *vad_state, int timeout_ms);

void fumo_afe_destroy(void);

#ifdef __cplusplus
}
#endif
