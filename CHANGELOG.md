# Changelog

What changes in Régie from one version to the next, newest first. The layout follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/).

1.0.0 is the first public version. The ones before it were test versions, never published.

## [Unreleased]

## [1.1.0] - 2026-12-31

### Added

- “Remove from Edits”, on the Edits page and in the menu of a video: the video leaves the page, keeps its stage, and its edit is kept. Opening the edit again, or changing it, brings the video back. An assistant can do it too.
- Sixty fonts for texts and subtitles instead of fourteen, sorted by family: punchy, modern, round, elegant, handwritten, retro. Each name is written in its own font, and you can search the list. A letter a font lacks is written in another one instead of showing as an empty box.
- Tabs at the top of the window, so you can work on several videos and projects at once. Each tab keeps its page, its folder and its own Back and Forward, and your tabs come back when you reopen Régie. Open one with “+”, with ⌘T (Ctrl+T on Windows), or by ⌘-clicking a link. Drag a tab to move it, or press Alt and an arrow key.
- Sounds in your folders: Régie finds the music, voice and sound effect files next to your videos and lists them under “In your folders” in the Library. Choose one to see it and play it in the side panel. A file is copied only when you add it.
- Folders that hold only sounds. When you add one, Régie asks whether to use its sounds in your videos or to publish them as podcasts.
- A “Voice” section in the Library, next to Music, Sound effects and Images.
- A first video editing screen: a “Montages” section and tab, “New edit” and “Edit” on a video, a Media panel and a Sounds panel next to the player, and files you can choose or drop into an edit.
- The tracks of an edit, under the player: your shots with their pictures, your voices, music and sound effects with their waveforms. Drag a file or a sound onto them, move, shorten, split or duplicate a shot, detach its sound, undo it all, and zoom from the whole edit down to a single frame. Every one of these also has its key, listed under “?”.
- A settings panel in an edit. Choose a shot to frame it, turn it, crop it, or set its sound; choose a sound for its volume, fades and speed; choose nothing for the format of the whole edit. You can also drag a shot or its corners right on the picture, and show the parts TikTok, Instagram or YouTube cover with their buttons.
- Export an edit to an MP4 video, with the “Export” button or ⌘E (Ctrl+E on Windows). Choose its name, size (720p, 1080p or 4K), frames per second and quality; Régie estimates how big the file will be and says what won't be in it. You can keep editing, change tabs or reload while it works: the tab shows how far along it is, “Stop” is one click away, and a message tells you when the video is ready, whether you or your AI started it.
- Export just the sound of an edit, as an M4A or WAV file. It goes next to your video and never replaces a file that's already there. Your AI can do it too.
- Your AI can work on an edit: read it, change it, look at images from it (one, or a sheet of several with the time under each) and export it. A new “montage” guide explains how. Start a new conversation with your AI after the update.
- Subtitles written from the voice in an edit: Régie listens to your shots and voice tracks on your computer and writes short subtitles, each at the moment it's said. Lines you've corrected can stay. Undo it like any other change.
- An export can also save the subtitles in an SRT file next to the video. Export it again without them and Régie removes its old file, unless you've changed it.
- When an edit has subtitles, the search and your AI read them instead of the transcript of the original video.
- A shot that is sped up or slowed down keeps its sound in step with its picture, with or without its original pitch.
- Text on top of the picture in an edit, with 37 ready-made styles sorted into families (titles, hooks, tags, quotes, neon, retro, handwriting, numbers), and images or videos laid over your shots. Each style is shown as your video will draw it, and moves when you point at it.
- Subtitles in 27 ready-made styles, one click for all of them: colored or boxed spoken word, one giant word, karaoke, neon, comic book, typewriter and more. Then adjust anything, correct or remove a line, or choose how many words show at a time.
- Text effects: capitals, letter spacing, gradient, shadow, glow, a rounded background or one per line, and new ways to come in, such as letter by letter or word by word.
- Your AI can pick any of these styles by its name.
- 51 transitions between shots, sorted by family (essentials, camera, light, digital, shapes, 3D, textures), each with an animated preview and a search box; a slow zoom in or out on a shot, light, contrast and saturation, and a speed from 0.5× to 2×.
- Record your voice over an edit with your microphone.
- 179 sound effects that come with Régie, in eight categories, your own fonts, and “Duplicate” to start a new video from one you already have.
- In an edit, removing, moving or trimming a shot never hides a sound behind another: the two go on separate tracks. Music added after the end starts at the beginning, where you can hear it.
- The disk cleanup shows how much the copies made for editing take, and lets you clear them. They're made again when you open the edit.
- Your AI can duplicate a video to start a new one from it, place one of the 179 sound effects that now come with Régie, and add or remove your own fonts.
- A sound found in your folders can be removed from the list, alone or with its whole folder, and put back. Its file does not move.
- Settings, “My folders”, lets you choose where new videos go, for each project and for videos without one.
- The Export panel shows the folder your video goes to, and lets you pick another one: it gets a copy, with its subtitle file, without ever replacing a file there, and “Show in Finder” opens that copy. Régie still keeps the video with its project. A copy placed in a project you already follow does not show up there as a second video, and leftovers of a copy cut short are cleared the next time Régie opens. Your AI can choose a folder too.
- Select several items at once in an edit: hold the mouse button in an empty spot of the tracks and drag a box around shots, texts, images, subtitles and sounds. Shift-click or ⌘-click (Ctrl-click on Windows) adds or removes one, and ⌘A (Ctrl+A) selects everything.
- Move, split, duplicate, copy, cut, paste or delete everything you selected in an edit as one change, with a single undo. The gaps between items stay the same.

### Fixed

- In a video, the handles that resize the tracks and the side panel sit on the edge they move.
- Duplicating a sound in a video no longer covers the one after it: the copy goes on another track. Trimming the start of music that runs past the end of the video no longer shortens it.
- In the calendar, the times on days of the previous and next month are easier to read.
- The calendar no longer needs a function that the first releases of macOS 14 do not have.
- While a notice with a button is on screen, ⌘Z (Ctrl+Z on Windows) undoes your last change instead of pressing that button.

### Changed

- A video created in a project now goes in its “Vidéos de Régie” folder instead of the root of the project. Videos already there do not move.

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
