<p align="center"><img src="docs/icon.png" width="96" alt="LASH"></p>

# LEVIATHAN ABI SOUND HELPER (LASH) by KASSIDY

**Узнаёт предметы в Arena Breakout: Infinite по звуку и показывает, что это может быть.** Для Windows 10 и 11, один файл, без установки.

[Скачать](../../releases/latest) · [Как пользоваться](#как-пользоваться) · [Проверить файл](#скачать-и-проверить) · [English](#english)

![Главное окно](docs/main.png)

> [!WARNING]
> **Используй на свой страх и риск.** Это неофициальный фанатский проект, с разработчиками игры он не связан. Программа только слушает звук компьютера: не читает память и файлы игры, ничего в неё не внедряет и ничего не нажимает. Но сторонний софт может нарушать правила игры, и за блокировку аккаунта автор не отвечает.

## Что умеет

- **«Этот звук»:** все вещи, которые звучат так же. В базе 137 предметов: 32 красных, 64 золотых и 41 фиолетовый.
- **«Похожий звук»:** группа, которую легко спутать на слух, если такая есть.
- **Показывает размер.** Квадратики в углу картинки помогают отличить вещи с одинаковым звуком.
- **Различает «взял» и «положил».** Для каждой группы записаны оба звука.
- **Успевает за быстрыми рывками**: в окне всегда последний звук.
- **Работает сквозь шум.** Громкость игры на распознавание не влияет.
- **Не мешает играть.** Клавиша старта, компактный вид, прозрачность. Клик по окну не забирает фокус у игры.
- **Обновляется сама.** Когда выходит новая версия, появляется кнопка «Обновить».
- **Русский и английский** интерфейс.

## Как пользоваться

1. Подойди к торговцу и нажми **«Старт»** или **F8**.
2. Перетащи предмет. Программа покажет, что звучит так же.
3. Если вещей несколько, сравни размер: квадратики в углу показывают, сколько клеток она занимает.
4. Закончишь: **«Стоп»** или снова **F8**.

![Похожий звук](docs/similar.png)

Красные идут первыми, потом золотые и фиолетовые. Полоска под картинкой показывает редкость.

### Настройки

| Настройка | Зачем |
|---|---|
| Устройство | Наушники или колонки, куда идёт звук игры |
| Порог | Насколько звук должен совпасть. Обычно хватает 33%. Показывает лишнее: подними до 50% |
| Прозрачность | Чтобы окно меньше закрывало игру |
| Клавиша | Любая. Буквы и цифры только вместе с Ctrl или Alt |
| При «Стоп» | Сворачивать окно или нет |
| Обновления | Проверить новую версию вручную |
| Права админа | Нужны, только если клавиша не срабатывает, пока открыта игра |

![Настройки](docs/settings.png)

### Если что-то не так

- **Полоска под «Стартом» не двигается:** выбери в настройках другое устройство.
- **Клавиша молчит в игре:** нажми «Перезапустить с правами».
- **Окна не видно поверх игры:** включи в игре режим «окно без рамки».
- **Вещь не распознаётся:** возможно, её нет в базе. Напиши в [Discord](https://discord.com/invite/X4NBcDF3Mr).

## Ограничения

- В базе нет вещей размером 1×3 и 3×1, фиолетовых 1×1, а также синих и ниже.
- Обновление игры может добавить новые вещи или поменять звуки.
- «Похожий звук» подобран по записям, это подсказка, а не точное совпадение.

## Скачать и проверить

Скачивай программу **только** со страницы [Releases](../../releases/latest).

> [!IMPORTANT]
> **Перед запуском сверь SHA-256.** Если в файле изменён хотя бы один байт, отпечаток будет другим.

**SHA-256 файла `LASH.exe`, версия <!--ver-->1.5.0<!--/ver-->:**

<code><!--sha-->81d9c614b19d8b75402d289875b35c3d85a5c8f71e7af5edb25cef46e7d3b381<!--/sha--></code>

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

## Обновления

При запуске программа спрашивает у GitHub, вышла ли новая версия. Если вышла, нажми зелёную кнопку «Обновить». Файл ставится только после сверки SHA-256. Проверить вручную можно в настройках. Звук и настройки никуда не отправляются.

## Обратная связь

Идеи и вещи, которые не распознаются, пиши в [Discord](https://discord.com/invite/X4NBcDF3Mr) или в [Issues](../../issues).

Автор: **KASSIDY** · [Twitch](https://twitch.tv/kassidyTV) · [Telegram](https://t.me/kassidytv) · [Discord](https://discord.com/invite/X4NBcDF3Mr) · [Поддержать](https://dalink.to/kassidytv)

## Лицензия

Программа бесплатна для личного использования, в том числе на стримах и в видео. Распространять изменённые версии, перевыкладывать и продавать её без разрешения автора нельзя. Полный текст в [LICENSE.txt](LICENSE.txt), сторонние компоненты в [THIRD-PARTY.txt](THIRD-PARTY.txt).

Изображения и звуки предметов принадлежат правообладателям Arena Breakout: Infinite.

---

# English

**Recognises items in Arena Breakout: Infinite by their sound and shows what they could be.** For Windows 10 and 11, a single file, nothing to install.

[Download](../../releases/latest) · [How to use](#how-to-use) · [Verify the file](#download-and-verify)

> [!WARNING]
> **Use at your own risk.** This is an unofficial fan project, not affiliated with the game's developers. The program only listens to your computer's sound: it does not read the game's memory or files, inject anything or press anything. Third-party software may still break the game's rules, and the author is not responsible for account bans.

## Features

- **This sound:** every item that sounds the same. The library has 137 items: 32 red, 64 gold and 41 purple.
- **Similar sound:** a group that is easy to confuse by ear, when there is one.
- **Shows the size.** The squares in the corner of a picture help tell apart items with the same sound.
- **Tells picking up from putting down.** Both sounds are recorded for every group.
- **Keeps up with quick drags**: the window always shows the latest sound.
- **Works through noise.** Game volume does not affect recognition.
- **Stays out of the way.** Start hotkey, compact view, transparency. Clicking the window does not take focus from the game.
- **Updates itself.** When a new version is out, an Update button appears.
- **Russian and English** interface.

## How to use

1. Go to the merchant and press **Start** or **F8**.
2. Drag an item. The program shows what sounds the same.
3. If there are several items, compare the size: the squares in the corner show how many cells an item takes.
4. When done, press **Stop** or **F8** again.

The program picks the language from Windows. To change it, open settings and choose **English** in the "Язык / Language" row.

Red items come first, then gold and purple. The line under a picture shows its rarity.

### Settings

| Setting | Purpose |
|---|---|
| Device | The headphones or speakers the game plays to |
| Threshold | How close a match must be. 33% suits most cases. If it shows too much, raise it to 50% |
| Transparency | Makes the window cover less of the game |
| Hotkey | Any key. Letters and digits only with Ctrl or Alt |
| On stop | Minimise the window or not |
| Updates | Check for a new version by hand |
| Admin rights | Only needed if the hotkey does not work while the game is open |

### Troubleshooting

- **The bar under Start does not move:** pick another device in settings.
- **The hotkey is silent in game:** press "Restart as admin".
- **The window is not visible over the game:** switch the game to borderless window mode.
- **An item is not recognised:** it may be missing from the library. Tell us on [Discord](https://discord.com/invite/X4NBcDF3Mr).

## Limitations

- The library has no 1×3 or 3×1 items, no purple 1×1 items and nothing blue or below.
- A game update may add new items or change sounds.
- Similar sound is picked from recordings. It is a hint, not an exact match.

## Download and verify

Download the program **only** from [Releases](../../releases/latest).

> [!IMPORTANT]
> **Check the SHA-256 before running the file.** If even one byte has changed, the fingerprint will be different.

**SHA-256 of `LASH.exe`, version <!--ver-->1.5.0<!--/ver-->:**

<code><!--sha-->81d9c614b19d8b75402d289875b35c3d85a5c8f71e7af5edb25cef46e7d3b381<!--/sha--></code>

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

## Updates

At start the program asks GitHub whether a new version is out. If it is, press the green Update button. The file is installed only after its SHA-256 is verified. You can also check by hand in settings. Your sound and settings are never sent anywhere.

## Feedback

Share ideas and items that are not recognised on [Discord](https://discord.com/invite/X4NBcDF3Mr) or in [Issues](../../issues).

Author: **KASSIDY** · [Twitch](https://twitch.tv/kassidyTV) · [Telegram](https://t.me/kassidytv) · [Discord](https://discord.com/invite/X4NBcDF3Mr) · [Support](https://dalink.to/kassidytv)

## License

The program is free for personal use, including on streams and in videos. Distributing modified versions, re-uploading or selling it without the author's permission is not allowed. Full text: [LICENSE.txt](LICENSE.txt), third-party components: [THIRD-PARTY.txt](THIRD-PARTY.txt).

Item images and sounds belong to the owners of Arena Breakout: Infinite.
