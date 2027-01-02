set(AQTK10_ENGINE "$ENV{AQTK10_DIR}")
if(AQTK10_ENGINE STREQUAL "")
    get_filename_component(AQTK10_ENGINE
        "${CMAKE_CURRENT_LIST_DIR}/../../../../aquestalk/engines/aquestalk10"
        ABSOLUTE)
endif()

set(AQTK10_DECOMP "${AQTK10_ENGINE}/port/src/decomp.c")
set(AQTK10_WASM_API "${AQTK10_ENGINE}/port/src/wasm_api.c")
set(AQTK10_GEN_IMAGE "${CMAKE_CURRENT_LIST_DIR}/gen_image_esp.py")
set(AQTK10_ESP_IMAGE "${CMAKE_CURRENT_LIST_DIR}/generated/image_esp.c")

if(NOT EXISTS "${AQTK10_DECOMP}" OR NOT EXISTS "${AQTK10_WASM_API}")
    message(FATAL_ERROR
        "AquesTalk10 sources not found at ${AQTK10_ENGINE}. "
        "Set AQTK10_DIR to the aquestalk10 engine directory.")
endif()

# ESP-IDF 会在 script 模式下 include 本文件收集依赖，这里不能用 add_custom_command。
execute_process(
    COMMAND python3 "${AQTK10_GEN_IMAGE}"
            --engine "${AQTK10_ENGINE}"
            --out "${AQTK10_ESP_IMAGE}"
    RESULT_VARIABLE AQTK10_GEN_RESULT
    OUTPUT_VARIABLE AQTK10_GEN_STDOUT
    ERROR_VARIABLE AQTK10_GEN_STDERR
)
if(NOT AQTK10_GEN_RESULT EQUAL 0)
    message(FATAL_ERROR
        "Failed to generate AquesTalk10 image:\n${AQTK10_GEN_STDOUT}\n${AQTK10_GEN_STDERR}")
endif()

idf_component_register(
    SRCS
        "${CMAKE_CURRENT_LIST_DIR}/generated/decomp_esp.c"
        "${AQTK10_WASM_API}"
        "${AQTK10_ESP_IMAGE}"
    INCLUDE_DIRS
        "include"
        "${CMAKE_CURRENT_LIST_DIR}"
        "${AQTK10_ENGINE}/port/src"
)

if(NOT CMAKE_SCRIPT_MODE_FILE)
    set_property(DIRECTORY APPEND PROPERTY CMAKE_CONFIGURE_DEPENDS
        "${AQTK10_GEN_IMAGE}" "${AQTK10_DECOMP}" "${AQTK10_ENGINE}/port/src/image.c")
    # 反编译 C 依赖 LP64 槽位和整数/指针混用，按 wasm32 移植同样关掉这些诊断。
    target_compile_options(${COMPONENT_LIB} PRIVATE
        -std=gnu11
        -fno-strict-aliasing
        -fwrapv
        # Xtensa 默认 unsigned char；反编译引擎按 x86-64 的 signed char
        # 比较 0x80 以上的音素码，否则 こんにちは 会返回 103。
        -fsigned-char
        -Wno-int-conversion
        -Wno-incompatible-pointer-types
        -Wno-int-to-pointer-cast
        -Wno-pointer-to-int-cast
        -Wno-pointer-sign
    )
endif()
