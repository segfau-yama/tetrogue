# フォント

`NotoSansJP.ttf` は Noto Sans JP (SIL OFL 1.1、`OFL.txt` 参照) のサブセットです。
元は google/fonts の `ofl/notosansjp/NotoSansJP[wght].ttf` (可変ウェイト、約9.6MB)。

収録範囲: ASCII、全角記号・全角英数 (U+FF01-FF5E)、ひらがな、カタカナ、
JIS X 0208 第1・第2水準の漢字と記号、ゲーム用記号 (・、。「」ー 〜 … 矢印 ■□●○ など)。
太さは Regular (wght=400) に固定しています。

## 作り方

```sh
pip install fonttools brotli
# chars.txt: 上の範囲の文字を並べたテキスト (EUC-JP の 0xA1A1-0xFEFE をデコードして得た文字 + ASCII + 全角 + かな + 記号)
pyftsubset NotoSansJP[wght].ttf --text-file=chars.txt --layout-features='*' --output-file=sub.ttf
python3 -m fontTools.varLib.instancer sub.ttf wght=400 -o NotoSansJP.ttf
```
