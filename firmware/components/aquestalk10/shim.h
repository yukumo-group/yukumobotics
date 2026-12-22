/* ESP32 打包用 shim：沿用 aquestalk10 反编译类型，数据镜像改为运行期指针。 */
#ifndef AQTK10_SHIM_H
#define AQTK10_SHIM_H

#include <stddef.h>
#include <stdint.h>
#include <stdbool.h>
#include <stdlib.h>
#include <string.h>
#include <stdio.h>

#ifdef __cplusplus
extern "C" {
#endif

typedef unsigned char undefined;
typedef unsigned char undefined1;
typedef unsigned short undefined2;
typedef unsigned int undefined4;
typedef unsigned long long undefined8;
typedef signed char sbyte;
typedef unsigned char byte;
typedef unsigned short ushort;
typedef unsigned int uint;
typedef unsigned int uint3;
typedef void code;

#define CONCAT11(a, b) ((unsigned short)((((unsigned int)(unsigned char)(a)) << 8) | (unsigned char)(b)))
#define CONCAT12(a, b) ((unsigned int)((((unsigned int)(unsigned char)(a)) << 16) | (unsigned short)(b)))
#define CONCAT22(a, b) ((unsigned int)((((unsigned int)(unsigned short)(a)) << 16) | (unsigned short)(b)))
#define CONCAT44(a, b) ((unsigned long long)((((unsigned long long)(unsigned int)(a)) << 32) | (unsigned int)(b)))
#define CONCAT53(a, b) ((unsigned long long)((((unsigned long long)(unsigned int)(a)) << 24) | ((unsigned int)(b) & 0xffffffu)))
#define CONCAT62(a, b) ((unsigned long long)((((unsigned long long)(unsigned short)(a)) << 16) | (unsigned short)(b)))
#define CONCAT71(a, b) ((unsigned long long)((((unsigned long long)(unsigned char)(a)) << 8) | (unsigned char)(b)))

/* Original data layout: image offset == original VMA - 0x100000.
 * decomp.c 通过带引号的 #include "shim.h" 使用引擎目录里的声明，必须保持数组。 */
extern unsigned char aq_image[];

typedef struct {
    unsigned int off;
    unsigned long long addend;
} AqReloc;

extern const AqReloc aq_relocs[];
extern const unsigned aq_num_relocs;

void aq_load_image(void);

#ifdef __cplusplus
}
#endif

#endif
