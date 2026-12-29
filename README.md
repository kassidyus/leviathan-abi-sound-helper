<p align="center"><img src="docs/icon.png" width="96" alt="LASH"></p>

# LEVIATHAN ABI SOUND HELPER (LASH) by KASSIDY

**Узнаёт предметы в Arena Breakout: Infinite по звуку и подсказывает, может ли вещь быть красной.** Для Windows 10 и 11, один файл, без установки.

[Скачать](../../releases/latest) · [Как пользоваться](#как-пользоваться) · [Проверить файл](#скачать-и-проверить) · [English](#english)

![Главное окно](docs/main.png)

> [!WARNING]
> **Используй на свой страх и риск.** Это неофициальный фанатский проект, с разработчиками игры он не связан. Программа только слушает звук компьютера: не читает память и файлы игры, ничего в неё не внедряет и ничего не нажимает. Но сторонний софт может нарушать правила игры, и за блокировку аккаунта автор не отвечает.

## Что умеет

- **Показывает все вещи с таким же звуком.** В базе 93 предмета: 32 красных, а также 43 золотых и 18 фиолетовых, которые звучат как красные.
- **Делает вывод по размеру.** Сразу видно, какой размер бывает только у красных, какой под вопросом, а какой точно не красный.
- **Различает «взял» и «положил».** Для каждой группы записаны оба звука.
- **Успевает за быстрыми рывками** и помнит три прошлых звука.
- **Работает сквозь шум.** Громкость игры на распознавание не влияет.
- **Не мешает играть.** Клавиша старта, компактный вид, прозрачность. Клик по окну не забирает фокус у игры.
- **Русский и английский** интерфейс.

## Как пользоваться

1. Подойди к торговцу и нажми **«Старт»** или **F8**.
2. Перетащи предмет. Программа покажет, что звучит так же.
3. Сравни размер вещи с подсказкой.
4. Закончишь: **«Стоп»** или снова **F8**.

![Выводы по размеру](docs/verdict.png)

| Подсказка | Что значит |
|---|---|
| **Красное 2×3** | С этим звуком и размером в базе только красные |
| **Может быть 2×2 (5 из 7)** | Такого размера семь вещей, пять из них красные |
| **Не красное 1×1** | Красных такого размера с этим звуком в базе нет |
| **Точно, Вероятно, Возможно** | Насколько чисто совпал звук |

Квадратики в углу картинки показывают размер, полоска снизу показывает редкость.

### Настройки

| Настройка | Зачем |
|---|---|
| Устройство | Наушники или колонки, куда идёт звук игры |
| Порог | Насколько звук должен совпасть. Обычно хватает 33%. Показывает лишнее: подними до 50% |
| Прозрачность | Чтобы окно меньше закрывало игру |
| Клавиша | Любая. Буквы и цифры только вместе с Ctrl или Alt |
| При «Стоп» | Сворачивать окно или нет |
| Права админа | Нужны, только если клавиша не срабатывает, пока открыта игра |

![Настройки](docs/settings.png)

### Если что-то не так

- **Полоска под «Стартом» не двигается:** выбери в настройках другое устройство.
- **Клавиша молчит в игре:** нажми «Перезапустить с правами».
- **Окна не видно поверх игры:** включи в игре режим «окно без рамки».
- **Вещь не распознаётся:** возможно, её нет в базе. Напиши в [Discord](https://discord.com/invite/X4NBcDF3Mr).

## Ограничения

- В базе нет вещей размером 1×3 и 3×1, фиолетовых 1×1, а также синих и ниже.
- Вывод «красное» верен для вещей из базы. Обновление игры может добавить новые вещи или поменять звуки.
- Повёрнутая вещь занимает клетки иначе: 2×3 превращается в 3×2.

## Скачать и проверить

Скачивай программу **только** со страницы [Releases](../../releases/latest).

> [!IMPORTANT]
> **Перед запуском сверь SHA-256.** Если в файле изменён хотя бы один байт, отпечаток будет другим.

**SHA-256 файла `LASH.exe`, версия <!--ver-->1.3.0<!--/ver-->:**

<code><!--sha-->появится после выпуска<!--/sha--></code>

1. Открой папку, куда скачался файл.
2. Зажми **Shift**, нажми правой кнопкой по пустому месту и выбери **«Открыть в терминале»** или «Открыть окно PowerShell здесь».
3. Вставь команду и нажми Enter:

   ```powershell
   Get-FileHash .\LASH.exe
   ```

4. Сравни строку **Hash** с отпечатком выше. Большие и маленькие буквы не важны.

✅ Совпало: это оригинальный файл.

❌ Не совпало: файл повреждён, изменён или это другая версия. Не запускай его и скачай заново.

Если Windows покажет синее окно SmartScreen, нажми «Подробнее» → «Выполнить в любом случае». Оно появляется, потому что у программы нет платной цифровой подписи.

## Обратная связь

Идеи и вещи, которые не распознаются, пиши в [Discord](https://discord.com/invite/X4NBcDF3Mr) или в [Issues](../../issues).

Автор: **KASSIDY** · [Twitch](https://twitch.tv/kassidyTV) · [Telegram](https://t.me/kassidytv) · [Discord](https://discord.com/invite/X4NBcDF3Mr) · [Поддержать](https://dalink.to/kassidytv)

## Лицензия

Программа бесплатна для личного использования, в том числе на стримах и в видео. Распространять изменённые версии, перевыкладывать и продавать её без разрешения автора нельзя. Полный текст в [LICENSE.txt](LICENSE.txt), сторонние компоненты в [THIRD-PARTY.txt](THIRD-PARTY.txt).

Изображения и звуки предметов принадлежат правообладателям Arena Breakout: Infinite.

---

# English

**Recognises items in Arena Breakout: Infinite by their sound and tells you whether an item could be red.** For Windows 10 and 11, a single file, nothing to install.

[Download](../../releases/latest) · [How to use](#how-to-use) · [Verify the file](#download-and-verify)

> [!WARNING]
> **Use at your own risk.** This is an unofficial fan project, not affiliated with the game's developers. The program only listens to your computer's sound: it does not read the game's memory or files, inject anything or press anything. Third-party software may still break the game's rules, and the author is not responsible for account bans.

## Features

- **Shows every item with the same sound.** The library has 93 items: 32 red, plus 43 gold and 18 purple that sound like a red one.
- **Concludes by size.** You see at once which size is only ever red, which is uncertain and which is not red.
- **Tells picking up from putting down.** Both sounds are recorded for every group.
- **Keeps up with quick drags** and remembers the three previous sounds.
- **Works through noise.** Game volume does not affect recognition.
- **Stays out of the way.** Start hotkey, compact view, transparency. Clicking the window does not take focus from the game.
- **Russian and English** interface.

## How to use

1. Go to the merchant and press **Start** or **F8**.
2. Drag an item. The program shows what sounds the same.
3. Compare the item's size with the hint.
4. When done, press **Stop** or **F8** again.

The program picks the language from Windows. To change it, open settings and choose **English** in the "Язык / Language" row.

| Hint | Meaning |
|---|---|
| **Red 2×3** | Every library item with this sound and size is red |
| **May be red 2×2 (5 of 7)** | Seven items have this size, five of them are red |
| **Not red 1×1** | No red item in the library has this sound and size |
| **Exact, Probably, Maybe** | How cleanly the sound matched |

The squares in the corner of a picture show its size, the line at the bottom shows its rarity.

### Settings

| Setting | Purpose |
|---|---|
| Device | The headphones or speakers the game plays to |
| Threshold | How close a match must be. 33% suits most cases. If it shows too much, raise it to 50% |
| Transparency | Makes the window cover less of the game |
| Hotkey | Any key. Letters and digits only with Ctrl or Alt |
| On stop | Minimise the window or not |
| Admin rights | Only needed if the hotkey does not work while the game is open |

### Troubleshooting

- **The bar under Start does not move:** pick another device in settings.
- **The hotkey is silent in game:** press "Restart as admin".
- **The window is not visible over the game:** switch the game to borderless window mode.
- **An item is not recognised:** it may be missing from the library. Tell us on [Discord](https://discord.com/invite/X4NBcDF3Mr).

## Limitations

- The library has no 1×3 or 3×1 items, no purple 1×1 items and nothing blue or below.
- "Red" is true for items in the library. A game update may add new items or change sounds.
- A rotated item takes its cells differently: 2×3 becomes 3×2.

## Download and verify

Download the program **only** from [Releases](../../releases/latest).

> [!IMPORTANT]
> **Check the SHA-256 before running the file.** If even one byte has changed, the fingerprint will be different.

**SHA-256 of `LASH.exe`, version <!--ver-->1.3.0<!--/ver-->:**

<code><!--sha-->available after release<!--/sha--></code>

1. Open the folder with the downloaded file.
2. Hold **Shift**, right-click an empty space and choose **"Open in Terminal"** or "Open PowerShell window here".
3. Paste the command and press Enter:

   ```powershell
   Get-FileHash .\LASH.exe
   ```

4. Compare the **Hash** line with the fingerprint above. Letter case does not matter.

✅ It matches: the file is original.

❌ It does not match: the file is damaged, altered or a different version. Do not run it, download it again.

If Windows shows a blue SmartScreen window, click "More info" → "Run anyway". It appears because the program has no paid code-signing certificate.

## Feedback

Share ideas and items that are not recognised on [Discord](https://discord.com/invite/X4NBcDF3Mr) or in [Issues](../../issues).

Author: **KASSIDY** · [Twitch](https://twitch.tv/kassidyTV) · [Telegram](https://t.me/kassidytv) · [Discord](https://discord.com/invite/X4NBcDF3Mr) · [Support](https://dalink.to/kassidytv)

## License

The program is free for personal use, including on streams and in videos. Distributing modified versions, re-uploading or selling it without the author's permission is not allowed. Full text: [LICENSE.txt](LICENSE.txt), third-party components: [THIRD-PARTY.txt](THIRD-PARTY.txt).

Item images and sounds belong to the owners of Arena Breakout: Infinite.
