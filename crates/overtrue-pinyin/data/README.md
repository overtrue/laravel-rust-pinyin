# Dictionary data

The file `dictionary.json` is generated from [overtrue/pinyin](https://github.com/overtrue/pinyin) compiled PHP dictionaries (`data/chars.php`, `data/words-*.php`, `data/surnames.php`), which trace to [mozillazg/pinyin-data](https://github.com/mozillazg/pinyin-data) and overtrue patch files.

Regenerate (with a checkout of overtrue/pinyin):

```bash
PINYIN_PHP_DATA=/path/to/pinyin/data php tools/gen_dictionary.php > crates/overtrue-pinyin/data/dictionary.json
```

Upstream licenses: MIT (overtrue/pinyin). Keep this attribution when refreshing data.