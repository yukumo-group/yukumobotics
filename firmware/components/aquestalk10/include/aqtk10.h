#pragma once

#include <stddef.h>

#ifdef __cplusplus
extern "C" {
#endif

typedef struct {
    int bas;
    int spd;
    int vol;
    int pit;
    int acc;
    int lmd;
    int fsc;
} aqtk10_voice_t;

void aqtk_init(void);
unsigned char *aqtk_synthe_utf8(const aqtk10_voice_t *voice, const char *koe, int *size);
unsigned char *aqtk_synthe_utf8_default(
    const char *koe,
    int bas,
    int spd,
    int vol,
    int pit,
    int acc,
    int lmd,
    int fsc,
    int *size);
void aqtk_free_wave(unsigned char *wav);
int aqtk_set_dev_key(const char *key);
int aqtk_set_usr_key(const char *key);

#ifdef __cplusplus
}
#endif
