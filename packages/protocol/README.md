# 设备协议草案

V1 计划由 ESP32-S3 提供 WebSocket 服务，手机主动连接。STA 或每台设备独立凭据保护的 SoftAP，控制前验证授权。BLE 配对后置。下例仅用于接口讨论。

```json
{"type":"motion.play","id":42,"name":"wave_right","speed":1.0}
{"type":"sensor.event","sensor":"touch_head","state":true}
{"type":"device.status","mode":"offline","motion":"idle"}
```

控制使用文本帧。动作按 ID 应答，重复 ID 避免重复执行。拒绝未知动作和越界速度，断连清空待执行队列并进入经台架验证的安全姿态。

音频先协商格式，再发二进制帧。16 kHz、16 位、单声道 PCM 每秒 32000 字节，20 ms 为 320 个样本、640 字节净载荷。流 ID、序号、字节序、结束标记、超时和缓冲深度待联调。先验证丢帧、重复结束与中断重连。
