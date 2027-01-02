# Régie

English · [Français](README.fr.md) · [Website](https://kevin-hdev.github.io/regie/)

Régie keeps track of your short videos, from the first script to the day they come out. You show it the folder your videos are in: it lists them with their script, cover, caption and music, and tells you what each one still needs before you publish it.

![Régie's Home page, with the example project](docs/images/accueil.en.webp)

It's a free app for Mac and Windows. It speaks English, French, Spanish, Italian, Russian and Traditional Chinese, and picks your computer's language the first time you open it. Your files stay in their folders: Régie doesn't move or rename them, and it has no account and no server.

*Régie* is the French word for a TV control room.

## Install it

**On a Mac** (Apple silicon, macOS 14 or later)

1. Download the `.dmg` file from the [latest version](https://github.com/Kevin-hDev/regie/releases/latest), open it, then drag Régie to Applications.
2. Open Régie. macOS blocks it the first time, because the app isn't signed with a paid Apple account.
3. Go to System Settings, Privacy & Security, scroll down to the message about Régie, then click “Open Anyway”. That button goes away after an hour: if you don't see it, open Régie again. You only do this once.

**On Windows** (64-bit, Windows 10 or 11)

1. Download the `.exe` file from the [latest version](https://github.com/Kevin-hDev/regie/releases/latest), then open it.
2. Windows shows a warning, for the same reason. Click “More info”, then “Run anyway”.

Later versions install in one click: their number shows up at the bottom left, Régie closes, then opens again up to date.

To read the speech in your videos, you need a processor from 2013 or later (AVX2).

The first time you open it, choose the folder your videos are in. To look around before showing it your own files, try the example: seven short gardening videos and one script.

## What it does

- **See where each video stands.** The stages are yours, and you decide what a video needs before it moves to the next one.
- **Finish a video.** Add music, set the volume and the fades, choose the cover, write the caption. The final version is a new file, next to yours.
- **Work on several videos at once.** Each one opens in its own tab, even when they come from different folders, and your tabs come back when you reopen Régie.
- **Check it before you publish.** Régie measures the video: a frozen picture, sound that's too quiet, a size or length the network won't accept. It also draws TikTok's or Instagram's buttons over the picture, so you can see which text they'll hide.
- **Read what's said.** It listens to your videos on your computer, lets you correct the sentences and turns them into subtitles. The listening model downloads once and weighs 1.6 GB.
- **Keep your music and its licenses.** The screenshot or invoice that proves your rights stays with the track. If someone files a claim, you export them together. Régie also lists the music, voices and sound effects it finds in your folders.
- **Note your ideas, release dates and stats.** Enter the views yourself, or connect your Metricool account: Régie reads your videos' dates, links and stats there, and changes nothing.
- **See your automatic replies.** Someone comments a word and gets your link in a private message: the list shows each word, the message that goes out and the link. Your AI fills it in, with Fewchat, ManyChat or another tool, or Régie reads your Fewchat itself. It only shows them; it doesn't create or stop any.
- **Edit a video.** Cut and arrange your shots, then add text, subtitles written from the voice, transitions, music and sound effects. Régie exports it to MP4 without touching your files.
- **Go back.** What you change can be undone from the history. Régie also copies its notes once a day, and you can go back to one of those backups. Your videos and music aren't copied.
- **Compress, convert or turn a video vertical**, or send files to your phone over Wi-Fi by scanning a code.

![An open video: the picture, the notes to address, and the sound on the timeline](docs/images/video.en.webp)

![An edit open: the text styles, the video, and its shots on the timeline](docs/images/montage.en.webp)

It never publishes anything for you. The theme starts out dark; you can switch it to light, or have it follow your computer.

## With an AI

An AI installed on your computer, such as Claude Code, can do in Régie what you do there: sort videos, write a script or a caption, add music, note a date or some stats. It can also work on an edit: cut and arrange it, add text, subtitles, transitions and sound effects, look at images from it, and export it. This access stays closed until you open it in Settings, “AI”. After that, even when Régie is closed, it wakes up without a window if your AI calls it.

In the same place, twelve boxes say what your AI may do: write texts, move files to the trash, go back to a backup, change the settings. They're all checked at first. When you uncheck one, Régie refuses that action and tells the AI why, and the AI can't check the box again itself. These boxes cover what goes through Régie: they don't hold back an AI that opens your computer's files on its own.

When it isn't sure, the AI leaves you a question on the Home page and moves on to the next video. You'll find what it changed in the history, where a batch of a hundred changes is undone in one go. Clearing the history or the old versions can't be undone, though: uncheck that box if you'd rather keep it to yourself. The AI publishes nothing, and what it throws away goes to the trash. Files it puts in a folder on its own are up to you to remove.

## What goes over the internet

Régie works offline. It goes online in four cases, and you can turn down all of them:

- once an hour at most, or when you click “Check now”, it asks GitHub for the number of the latest version. It only downloads that version if you click it or if your AI asks for it;
- if you ask, it downloads the listening model from Hugging Face;
- if you connect your Fewchat, it reads your automations there, at the address you give. Your login stays in your computer's keychain. If you go through Instagram, a Régie window opens your Fewchat and then Instagram's page, and only keeps the Fewchat login;
- if you connect your Metricool account, it reads it when it opens, then every hour. You accept in your browser, on Metricool's page: Régie never sees your password and is only allowed to read.

No usage statistics are sent.

## A problem, an idea

Open an [issue on GitHub](https://github.com/Kevin-hDev/regie/issues), in English or in French. Attach the log if something failed: in Settings, “History and version”, click “Show log”. It holds no file names and none of your text. For a security flaw, don't open an issue, everyone would read it: use the “Report a vulnerability” button in the [Security](https://github.com/Kevin-hDev/regie/security) tab.

## Build it yourself

You need Rust, Node.js 22 or later, `tauri-cli` 2 and three programs that ship with the app: `ffmpeg`, `ffprobe` and `whisper-cli`. The recipe `outils/programmes/fabriquer.sh` builds them; its first lines say what it needs on a Mac and for Windows.

On a Mac, with a new working folder for the recipe:

```bash
npm ci
outils/programmes/fabriquer.sh ~/regie-programmes
outils/livrer-mac.sh
```

The installer ends up in `target/release/bundle/dmg`. For Windows, follow [the GitHub workflow](.github/workflows/windows.yml), which shows the whole build.

The code, its comments and its technical docs are in French. How the code is organized, and why, is in [docs/architecture.md](docs/architecture.md). What changes from one version to the next is in [CHANGELOG.md](CHANGELOG.md).

## License

Régie's code is under the [MIT license](LICENSE). The app ships with FFmpeg and x264 (GPL), LAME and dav1d, which read and make the videos, and with whisper.cpp (MIT), which listens to the speech. Their exact sources come with every version, and you can read all the license texts in the app, under “About”.

TikTok, Instagram, YouTube, Facebook, X, LinkedIn, Claude, Metricool and Fewchat belong to their owners. Régie isn't affiliated with them or approved by them: it shows their name and logo to say which service it's talking about.
