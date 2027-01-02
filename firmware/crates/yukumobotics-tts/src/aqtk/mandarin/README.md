# 板上中文拟音

AQ10 的 `koe` 可传中文原文或假名。含汉字的输入走中文查表；日语用既有假名格式。中文模式支持阿拉伯数字逐位读、英文字母逐个拼读和常见标点。缺字会返回错误。音节先按 1–5 调生成两级音高，再转换为 AQ10 假名、重音和句切符号。分块边界落在完整音节之间。

`characters.bin` 是 U+4E00–U+9FFF 的小端 u16 直接索引表，0 表示缺字。高位为音节索引，低三位为声调。短语候选由生成脚本选定，表中只存与默认读音不同的条目。运行时二分找到首字的候选区，选最长匹配。词表和假名表随固件放入只读段，不加载 SQLite。

在本目录运行以下命令即可重建，固件日常编译直接使用生成结果。

```sh
python3 generate.py /path/to/Yukkuri-Mandarin /path/to/pinyin-data /path/to/phrase-pinyin-data
```

- 音节声部、韵部和轻声短读来自 SQLite 数据库。声调处理参考其音高轮廓，板上使用简化的连读规则。[Yukkuri-Mandarin 8289ce7](https://github.com/wubzbz/Yukkuri-Mandarin/tree/8289ce7d28110eb2f6b5ab81154ba10aab72e02f)
- 单字使用第一个读音。[pinyin-data 5294a27](https://github.com/mozillazg/pinyin-data/tree/5294a278fbb187bd8fe966b7e83151e0416f22b3)
- 词组读音来自 large_pinyin.txt。[phrase-pinyin-data 99b9fa8](https://github.com/mozillazg/phrase-pinyin-data/tree/99b9fa87503f6598c94dd7c083c170b71675410b)

上游许可见 [LICENSES.txt](LICENSES.txt)。
