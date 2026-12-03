# フォント

`NotoSansJP.ttf` は Noto Sans JP (SIL OFL 1.1、`OFL.txt` 参照) のサブセットです。
元は google/fonts の `ofl/notosansjp/NotoSansJP[wght].ttf` (可変ウェイト、約9.6MB)。

収録範囲: ASCII、全角記号・全角英数 (U+FF01-FF5E)、ひらがな、カタカナ、
JIS X 0208 第1・第2水準の漢字と記号、ゲーム用記号 (・、。「」『』ー〜…“”‘’×÷→←↑↓●○■□▲△▼▽★☆♪)。
太さは Regular (wght=400) に固定しています (可変のままだと約4.4MB)。結果は約2.6MBです。

## 作り方

作業用のフォルダで、元のフォントを `NotoSansJP[wght].ttf` として置いて実行します。`chars.txt` は生成物なので、コミットしません。

```sh
pip install fonttools brotli

# 収録する文字(chars.txt)を作る。JIS X 0208 は EUC-JP の 0xA1A1-0xFEFE をデコードして得る。
python3 - <<'PY'
chars = set(chr(c) for c in range(0x20, 0x7F))
for hi in range(0xA1, 0xFF):
    for lo in range(0xA1, 0xFF):
        try:
            chars.add(bytes([hi, lo]).decode('euc_jp'))
        except Exception:
            pass
chars |= set(chr(c) for c in range(0xFF01, 0xFF5F))
chars |= set("・、。「」『』ー〜…“”‘’×÷→←↑↓●○■□▲△▼▽★☆♪")
chars |= set(chr(c) for c in range(0x3041, 0x3097))
chars |= set(chr(c) for c in range(0x30A1, 0x30FB))
open('chars.txt', 'w', encoding='utf-8').write(''.join(sorted(chars)))
PY

# サブセットにして、太さを Regular に固定する。
pyftsubset 'NotoSansJP[wght].ttf' --text-file=chars.txt --layout-features='*' --output-file=sub.ttf
python3 -m fontTools.varLib.instancer sub.ttf wght=400 -o NotoSansJP.ttf
```
