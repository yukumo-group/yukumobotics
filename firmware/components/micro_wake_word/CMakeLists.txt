set(FRONTEND_DIR "${CMAKE_CURRENT_SOURCE_DIR}/tensorflow/lite/experimental/microfrontend/lib")
set(KISSFFT_DIR "${CMAKE_CURRENT_SOURCE_DIR}/third_party/kissfft")

idf_component_register(
    SRCS
        "mww.cpp"
        "${FRONTEND_DIR}/fft.cc"
        "${FRONTEND_DIR}/fft_util.cc"
        "${FRONTEND_DIR}/filterbank.c"
        "${FRONTEND_DIR}/filterbank_util.c"
        "${FRONTEND_DIR}/frontend.c"
        "${FRONTEND_DIR}/frontend_util.c"
        "${FRONTEND_DIR}/log_lut.c"
        "${FRONTEND_DIR}/log_scale.c"
        "${FRONTEND_DIR}/log_scale_util.c"
        "${FRONTEND_DIR}/noise_reduction.c"
        "${FRONTEND_DIR}/noise_reduction_util.c"
        "${FRONTEND_DIR}/pcan_gain_control.c"
        "${FRONTEND_DIR}/pcan_gain_control_util.c"
        "${FRONTEND_DIR}/window.c"
        "${FRONTEND_DIR}/window_util.c"
        "${KISSFFT_DIR}/kiss_fft.c"
        "${KISSFFT_DIR}/kiss_fftr.c"
    INCLUDE_DIRS
        "include"
        "."
        "${KISSFFT_DIR}"
    REQUIRES
        esp-tflite-micro
)

target_compile_definitions(${COMPONENT_LIB} PRIVATE FIXED_POINT=16)

# esp-tflite-micro 1.3.3 的 conv kernel 残留了逐层耗时 printf，串口会被刷屏。
set(CONV_CC "${CMAKE_BINARY_DIR}/../managed_components/espressif__esp-tflite-micro/tensorflow/lite/micro/kernels/esp_nn/conv.cc")
if(EXISTS "${CONV_CC}")
    file(READ "${CONV_CC}" CONV_SRC)
    string(REGEX REPLACE
        "[ \t]*printf\\(\"time this conv instance:[^\n]*\n[ \t]*printf\\(\"in \\(%d, %d, %d\\), filter \\(%d, %d, %d\\)[^\n]*\n[ \t]*filter->dims->data\\[2\\], filter->dims->data\\[1\\], filter->dims->data\\[3\\]\\);\n"
        ""
        CONV_SRC_PATCHED
        "${CONV_SRC}")
    if(NOT CONV_SRC STREQUAL CONV_SRC_PATCHED)
        file(WRITE "${CONV_CC}" "${CONV_SRC_PATCHED}")
        message(STATUS "Patched leftover conv debug printfs in ${CONV_CC}")
    elseif(CONV_SRC MATCHES "time this conv instance")
        message(FATAL_ERROR "Failed to patch leftover conv debug printfs in ${CONV_CC}")
    endif()
endif()
