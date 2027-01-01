# Changelog

What changes in Régie from one version to the next, newest first. The layout follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/).

1.0.0 is the first public version. The ones before it were test versions, never published.

## [Unreleased]

## [1.1.0] - 2027-01-02

### Added

**Work on several videos at once**

- Tabs at the top of the window. Each one keeps its page and its folder, and they come back when you reopen Régie. Open one with “+” or ⌘T (Ctrl+T on Windows), and drag it to move it.

**The sounds in your folders**

- Régie finds the music, voices and sound effects next to your videos and lists them in the Library, under “In your folders”. A file is copied only when you add it, and you can take a sound or a whole folder off the list.
- A folder can hold only sounds, to use in your videos or to publish as podcasts.
- A “Voice” section in the Library, next to Music, Sound effects and Images.

**With your AI**

- It can work on an edit like you do: read it, change it, look at images from it and export it. It can also duplicate a video, choose a style by its name, and place the sound effects that come with Régie. Start a new conversation with your AI after the update.

**Settings**

- “My folders” lets you choose where new videos go, for each project and for videos without one.

**Edit a video in Régie**

- An “Edits” page, with “New edit” there and “Edit” on a video. Drop in your files, then move, shorten, split or duplicate each shot under the player, and zoom from the whole edit down to a single frame. Every action has its key, listed under “?”.
- Frame, turn or crop a shot, right on the picture if you like, and see the parts TikTok, Instagram or YouTube cover with their buttons. Slow it down or speed it up, from 0.5× to 2×, with or without its original pitch. Add a slow zoom, and set its light, contrast and saturation.
- Text over the picture, in 37 ready-made styles, and images or videos laid over your shots.
- Subtitles written from the voice, on your computer, in 27 styles: one click changes them all. Correct a line, remove it, or choose how many words show at a time.
- 60 fonts, 51 transitions and 179 sound effects come with Régie, sorted by family. You can add your own fonts.
- Volume, fades and speed for each sound, and your own voice recorded over the edit with your microphone.
- Select several items by dragging a box around them, then move, copy or delete them together. One undo brings them all back.
- Export to MP4 in 720p, 1080p or 4K, or only the sound in M4A or WAV. The subtitles can go in an SRT file next to it. You can send a copy to a folder you choose, and an export never replaces a file of yours.
- “Duplicate” starts a new video from one you already have. “Remove from Edits” takes a video off the page and keeps its edit.
- The disk cleanup shows how much the copies made for editing take, and lets you clear them. They're made again when you open the edit.

### Changed

- A video created in a project now goes in its “Vidéos de Régie” folder instead of the root of the project. Videos already there do not move.

### Fixed

- Duplicating a sound in a video no longer covers the one after it: the copy goes on another track.
- Trimming the start of music that runs past the end of the video no longer shortens it.
- In a video, the handles that resize the tracks and the side panel sit on the edge they move.
- In the calendar, the times on days of the previous and next month are easier to read, and the page opens on the first releases of macOS 14.
- While a notice with a button is on screen, ⌘Z (Ctrl+Z on Windows) undoes your last change instead of pressing that button.

## [1.0.0] - 2026-12-28

First public version. It has everything listed under 0.9.0 and 0.9.1, plus this:

### Added

- An “AI” tab in Settings, with twelve boxes that say what your AI may do in Régie. They're all checked at first, and an AI can't change them.
- A light theme. Settings, “Appearance” offers dark, light, or the same as the computer.
- A “Check now” button in Settings, “History and version”, to look for a new version right away.
- A notice on the Home page when the daily backup fails, and when an AI has gone back to a backup.

### Changed

- In the history, your changes and your AI's changes each have their own room: one no longer pushes the other out. The same goes for old versions of your texts and covers, and for backups.
- The link between Régie and your AI has a new version. After the update, start a new conversation with your AI.
- Leaving the example clears everything Régie kept in it.

### Fixed

- What an AI rewrites can be undone for as long as what it removes.
- Going back to a backup picks up where it stopped if the computer shuts down halfway.
- File names no longer keep an invisible line break.

### Security

- A full review of the app, with tighter limits on file sizes, paths, backups, network replies and the programs Régie runs.

## [0.9.1] - 2026-12-27

Test version, not published.

### Added

- Settings sorted into categories, each with its own page.
- Backups of Régie's notes: once a day, when you ask, and before going back to an earlier one.
- Notifications when an AI asks you a question, a long job ends, a release time comes or a new version is out.
- Open Régie when the computer starts, and keep it running with its window closed.
- First day of the week, time format, usual release time, the language you speak most often, subtitle line length, text size and disk space limit.
- The language can be chosen on the welcome screen.

## [0.9.0] - 2026-12-27

First complete version, not published.

### Added

- Videos read from your own folders, with your own stages, and what each one still needs.
- Notes pinned to a moment of the video, scripts, captions for each network, and covers.
- Music and sound effects on several tracks, with cuts, volume and fades.
- A library of music, sound effects and images, with licenses and proof of rights.
- A check before publishing: frozen pictures, sound level, size, length and what the networks' buttons hide.
- Speech read on the computer, corrections and subtitles.
- Calendar, stats, ideas and automatic replies.
- Metricool and Fewchat connections, read-only.
- Toolbox, disk cleanup, and sending files to a phone over Wi-Fi.
- Access for an AI on the same computer, closed until you open it, with a history to undo what it changes.
- One-click updates, checked against Régie's signature before they install.
- Six languages: French, English, Spanish, Italian, Russian and Traditional Chinese.
