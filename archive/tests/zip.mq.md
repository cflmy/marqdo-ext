---
import:
  archive: "@archive"
  fs_lib: "std:fs/file"
---

# @exec zip_test

## 构造恶意ZIP

`params(文件名, 数据, 制版高字节, 外属性高16, 重复一次)`

构造最小合法格式但带特定安全缺陷的 ZIP 字节列表用于预检测试。

**名 = archive.文本转字节(文件名)**

**名长 = 长度(名)**

**数长 = 长度(数据)**

**crc = archive.计算CRC32(数据)**

**本地头 = list.concat([80, 75, 3, 4, 20, 0, 0, 8, 0, 0, 0, 0, 33, 0], list.concat(archive.写小端32(crc), list.concat(archive.写小端32(数长), list.concat(archive.写小端32(数长), list.concat(archive.写小端16(名长), [0, 0])))))**

**本地段 = list.concat(本地头, list.concat(名, 数据))**

**中央头 = list.concat([80, 75, 1, 2, 20, 制版高字节, 20, 0, 0, 8, 0, 0, 0, 0, 33, 0], list.concat(archive.写小端32(crc), list.concat(archive.写小端32(数长), list.concat(archive.写小端32(数长), list.concat(archive.写小端16(名长), list.concat([0, 0, 0, 0, 0, 0, 0, 0, 0, 0], list.concat(archive.写小端16(外属性高16), [0, 0, 0, 0])))))))**

**中央段 = list.concat(中央头, 名)**

**数量 = 1**

`if 重复一次`

**中央段 = list.concat(中央段, 中央段)**

**数量 = 2**

`end`
**尾记录 = list.concat([80, 75, 5, 6, 0, 0, 0, 0], list.concat(archive.写小端16(数量), list.concat(archive.写小端16(数量), list.concat(archive.写小端32(长度(中央段)), list.concat(archive.写小端32(长度(本地段)), [0, 0])))))**

`return list.concat(本地段, list.concat(中央段, 尾记录))`

## main

**建源 = fs_lib.创建目录("input")**

**写二 = archive.写文件原始字节("input/data.bin", [0, 255])**

**打包 = archive.打包ZIP目录("input", "bundle.zip")**

**超预算 = archive.解包ZIP到目录("bundle.zip", "too-large", {max_bytes: 1})**

**超预算无残留 = not fs_lib.存在("too-large").value**

**正常解包 = archive.解包ZIP到目录("bundle.zip", "output")**

**解回字节 = archive.读文件原始字节("output/data.bin")**

**目标冲突 = archive.解包ZIP到目录("bundle.zip", "output")**

**穿越ZIP = 构造恶意ZIP("../outside.txt", [110, 111], 3, 33188, false)**

**写穿越 = archive.写文件原始字节("escaping.zip", 穿越ZIP)**

**解穿越 = archive.解包ZIP到目录("escaping.zip", "escaped")**

**穿越无残留 = not fs_lib.存在("escaped").value**

**链接ZIP = 构造恶意ZIP("link", [97], 3, 41471, false)**

**写链接 = archive.写文件原始字节("symlink.zip", 链接ZIP)**

**解链接 = archive.解包ZIP到目录("symlink.zip", "links")**

**链接无残留 = not fs_lib.存在("links").value**

**重复ZIP = 构造恶意ZIP("dup.txt", [97], 3, 33188, true)**

**解重复 = archive.解包ZIP字节(重复ZIP)**

**坏CRC = archive.打包ZIP字节([{path: "ok.bin", bytes: [1, 2, 3]}]).value**

**篡改 = list.concat(archive.切片字节(坏CRC, 0, 36), list.concat([99], archive.切片字节(坏CRC, 37, 长度(坏CRC))))**

**解坏CRC = archive.解包ZIP字节(篡改)**

`return {建源: 建源.ok, 打包: 打包.value, 超预算码: 超预算.code, 超预算无残留: 超预算无残留, 正常解包: 正常解包.value, 解回字节: 解回字节.value, 目标冲突码: 目标冲突.code, 穿越码: 解穿越.code, 穿越无残留: 穿越无残留, 链接码: 解链接.code, 链接无残留: 链接无残留, 重复码: 解重复.code, 坏CRC码: 解坏CRC.code}`
