# Changes

What is under a version here becomes the text of its release, and what the program shows before it updates. So it is written for
those who use AT Desktop: what they will notice, in plain words.

## 2.8.0

### New

- **A status bar at the top, as on a Mac:** *Settings → Bar → Status bar*. It has Start and the app in front at the left, Touch in the middle, and weather, keyboard language, sound, battery, network, search, Control Center and the date at the right. Windows that fill the screen begin under it, so Touch no longer covers their tabs. It comes in three sizes, with an opacity of its own and a switch for every item.
- **A dock with only the apps** goes with it. A notification comes at its right, and the two stay in the middle of the screen together.
- **The size of the taskbar** can be chosen under *Settings → Bar*, apart from that of the status bar.
- **Bluetooth:** headphones and speakers can be connected and disconnected on the Bluetooth page.
- **Hibernate** in the power menu, on Touch and in search, where Windows allows it.

### Fixed

- Scrolling through all apps in Start stuttered while their icons were arriving.
- A relaxed animation speed made scrolling slow.

## 2.7.1

### Fixed

- Touch had a thin light line around its round corners when something dark was behind it and the wallpaper is bright.

## 2.7.0

### New

- Choose what Touch shows while nothing plays: the clock, the eyes, or both in turns. It is under *Settings → Touch → Eyes*.

## 2.6.1

### New

- The eyes on Touch follow the pointer without a delay, and turn their head with it. When it rests they blink and look around as before. Both have a switch under *Settings → Touch → Eyes*.

### Changed

- The eyes on Touch take turns with the clock in the same place: Touch keeps its size, and the eyes fit into it.
- They come more often: 10 seconds of the clock, then the eyes. *Settings → Touch → Eyes → How often they come* has 5 and 30 seconds as well.
- The file to download has the version in its name.

## 2.6.0

### New

- **Water in amounts of your own:** *Settings → Touch → Water* takes any amount for a glass and for the goal of a day, such as "330" or "1.5 L".

### Changed

- Panels, menus and the bar throw no shadow any more. *Settings → Appearance → Shadows* brings it back.

## 2.5.0

### New

- **No notification twice:** *Settings → Notifications → Only AT Desktop shows them* keeps the banners of Windows away. It turns on "Do not disturb" of Windows while AT Desktop runs, and off again when it ends. Everything still arrives.
- **Running text:** a notification comes in from the right and passes through the pill in one line, without making it taller. *Settings → Notifications → Running text* goes back to two lines.

### Changed

- The home panel opens with the notifications, which stand on the left now. To-dos are on the right.

## 2.4.0

### New

- **A new Touch.** It opens as a pane of glass with a row of tabs at the top and everything on cards below. A dot under the tabs glides to the page you choose. Its arrangement follows [PixelPerch](https://github.com/Rover1218/PixelPerch) by Rover1218.
- **Search** on Touch: apps, files, settings and the web, and what you opened last.
- **Notes:** write something down. It is saved by itself and stays on this computer.
- **AI:** fourteen assistants, one click away in your browser.
- **Notifications**, **screen time** for a day, seven days or a month, and **pictures for the desktop** have pages of their own.
- **System** draws processor, memory, disk and network as lines, and lists what needs most of them.
- **Dynamic Island:** Touch can be a pill that floats below the edge, as on an iPhone, instead of a notch. *Settings → Touch → Shape* has both.
- *Settings → Touch* has the date beside the clock.

### Changed

- Closed and open, Touch has one colour, and *Opacity* sets how much of the blurred wallpaper shows through both. The hollow corners beside it are gone.
- Every page of Touch has the same size now. The calendar shows the appointments of the day and takes new ones, the clipboard shows cards with a search, and files lie side by side.

## 2.3.0

### New

- **Eyes** that take the place of the clock on Touch now and then, while nothing plays. They light up, look around, narrow and turn red, blink and are gone. *Settings → Touch → Eyes* has their shape, size and colour, how often they come and how long they stay.
- **Hello:** after unlocking, Touch writes a word by itself, as on a Mac. *Settings → Touch → Hello* sets what it says, its size, colour and speed, and shows it at once. Vietnamese is written in the same hand as everything else.

## 2.2.0

### New

- **Dock:** the apps float in the middle of the edge, as on a Mac, with what tells something in the left corner and the status in the right one. Choose it under *Settings → Bar → Shape of the bar*, next to a full bar and islands. Both corners can be switched off there; the left one then only comes when there is something to tell.
- Two fingers to the left or right on a touchpad turn the pages of Touch, one page for each swipe.
- Every page of Touch can be switched off under *Settings → Touch → Pages on Touch*.

### Changed

- Touch always opens on its first page.

## 2.1.2

The first release of AT Desktop, which continues T taskbar. The settings stay where they are.

### New

- **Touch**, an island at the top edge of the main screen. At rest it shows the time, what plays or the timer, and lets the background through. Pointed at, it opens into eleven pages: an overview for the day or for work, music, a calendar with Vietnamese lunar dates, water, to-dos, focus, files, clipboard, system, a control center and the weather.
- It closes when the pointer leaves, unless it is pinned. The wheel turns its pages, and it can be moved by its date.
- *Settings → Touch* has everything about it: how it opens, its opacity at rest, the first page, the water goal and the glass, the length of a focus session and the town.
- *Settings → Bar → Music on the bar* keeps what plays off the bar.
- *Settings → General → Install on this computer* copies the program to where programs belong, with a shortcut in Start. The downloaded file is not needed after that.

### Changed

- The program is called AT Desktop, and its file `ATDesktop.exe`. If T taskbar started with Windows, AT Desktop does so in its place.

## 1.1.2

### Fixed

- Where a policy switches location off, Windows gives no program the list of Wi-Fi networks, and the Wi-Fi page stayed empty. T taskbar
  now opens the list of Windows itself there.
- After unlocking the computer the bar could come back squeezed.
- Maximised windows could end under the bar, mostly on another screen.

## 1.1.1

### Changed

- An app that wants you has a red frame, instead of a dot in another colour.
- The frame goes when the app stops calling, for example because you have read the message on your phone, if the app tells Windows so.
  With a right click you can remove it yourself: "Mark as read".

## 1.1.0

### New

- The wave that runs through the apps under the pointer is twice as high, and Settings → Bar → Apps → "Wave height" sets how high.

## 1.0.1

### Fixed

- With many programs that start with Windows, T taskbar could come minutes after signing in. It no longer waits for them.

## 1.0.0

The first release of T taskbar, a modified version of Smooth 0.6.0.

### New

- **Full width:** one background from edge to edge, with lines between the parts. Drag a line to change the widths.
- **Tiles:** every app icon sits in a rounded square of the same size.
- **Corner rounding** can be set for the apps, the pill, the other islands, panels and menus.
- **Another screen** shows the apps that are open on it, from the left, with weather, network, sound, battery and clock.
- A new icon.

### Changed

- The program is called T taskbar, and its file `Ttaskbar.exe`.
- All islands are equally tall.
- The date and the battery percentage are as bold as the time, and the battery has a sign in thin lines.
- It does not look for updates.

# Smooth, up to the version T taskbar is based on

## 0.6.0

### New

- Smooth speaks 16 languages: English, Czech, German, Spanish, French, Italian, Hungarian, Polish, Portuguese, Vietnamese, Turkish,
  Russian, Japanese, Korean, and Chinese in both ways of writing. It follows the language of Windows, or the one you choose under
  Settings → General.
- "Dentist tomorrow 3pm" works in all of them, and so does a timer. Smooth also understands the languages of the keyboards you have
  installed.
- A button in the corner shows the desktop, and a second click brings your windows back. Turn on "Show desktop" under Settings → Bar →
  Islands. It can be dragged along the bar like the others.
- Win and Alt+Tab can open Smooth in full-screen games too. They follow what you chose under Settings → Shortcuts.
- Win+N opens the notifications, Win+Ctrl+V the volume of each app, and Ctrl+Esc opens Start.
- The clipboard list has a button that clears everything you did not keep, and buttons to copy, keep and delete on the chosen row.
- The limits of Claude can come from the Claude app, without Claude Code. Choose it under Settings → AI limits.
- A click on the cover or the title of a song opens its player.
- Alt+Tab shows a picture of minimized windows.
- Your own events count down in the pill, not only those from calendar links.
- The list of Wi-Fi networks has a button to look again.
- Every download comes with a checksum and a proof that it was built from the public code.

### Better

- The settings stay open next to other windows, so you can look something up while you change them.
- Login codes from notifications are not written to the disk, unless you keep one. Those that older versions kept there are removed.
- Notifications are read only while something shows them, and only when there are new ones.
- The bars of the player follow the music, also when it is quiet or plays on another output.
- Live wallpapers keep moving while a panel is open.
- Panels leave the disks and the power settings alone until something shows them, so they open faster.
- Search finds names with more accents without typing them, and knows more kinds of web addresses.
- Chinese, Japanese and Korean text is drawn inside the field while you compose it.
- Removing Smooth leaves nothing behind that it added elsewhere.
- The language no longer depends on your region. With Windows in English, Smooth is in English.

### Fixed

- The Start menu of Windows should no longer open together with ours. That happened with games like Counter-Strike 2, on a busy PC, and
  next to PowerToys. If it still does for you, tell us in which game.
- Start opens only when Win was pressed alone, not after a longer shortcut.
- The taskbar of Windows hides also when Smooth starts before it. A restart of Explorer is no longer held up, and icons in the background
  come back after it.
- With space reserved for the bar, windows end where it begins again.
- The bar stays while the menu of an icon in the background is open. Their menus open next to them, and a double click reaches them.
- Notifications of Windows make their sound again.
- Smooth joins WPA3 and older WPA networks, and keeps a saved network when joining fails.
- The brightness of a laptop screen is right on battery, and quick settings notice the charger and waking up.
- Previews of windows come back after the graphics driver was reset.
- A window closed in Alt+Tab no longer leaves a gap, and a last row that is not full stands in the middle.
- "Draw on it" opens the picture in newer versions of the Snipping Tool.
- Space on a button no longer types a space into the search field as well.
- Cleared notifications stay cleared.
- The pill names only programs that really use the microphone.
- The limits of Codex come from the newest session of the account you use.
- Events that repeat once a quarter, every two weeks or on extra dates show on the right days.
- Login codes that look like a year are found, and telephone numbers are not taken for one.
- The calculator reads 5,000 as five thousand, and a price is no longer taken for a time.
- A copy of more than 500 files is kept whole.
- "Run as administrator" keeps what a shortcut hands to its program.
- Steam games are in Start once, not twice.

More than fifty people made this version. For the languages, thank you @AlexBrin, @ltwpzhg3794-cmyk, @NikolaJyun, @giorno3247, @nazunamoe,
@networkchannel, @pavelsiller, @ardakrt, @aquirozdev, @DeadforKen, @miguepaintball, @VitorAf0nso, @luh3o, @recn1, @23xjzjdfqif123175,
@Carpethuret and @Taekominami! For everything else, thank you @4i8, @9050nasser, @AakashMutum, @adityasinha-4real, @akashsaladi,
@benoitzelsmann, @BlackSoul1337, @CJKaufman, @cremedebacuri, @Danielxpj, @daviddimi, @demacrook, @DizaDesire, @dxrk666, @fransobral,
@GOLDSTEALTH, @Hasher95, @Incognito391, @Istiak-ahamed, @lemon079, @lunar-me, @mirpri, @MMETehrani, @Normolo, @p4c1f1cu5, @pyrosensei,
@RevKM, @rudycelekli, @saltlake002, @ssh-gaurav, @uqruu8, @vijaydotin, @vladimirdeynichenko, @VoolFI71, @webtools-dotcom, @X1nDi, @Xiasts,
@yrCodem, @yuvrajsarvaiya505-lgtm, @damian5602, @melkor2193 and @brnmadalena, and everyone who wrote down what went wrong!

## 0.5.0

### New

- Icons of programs in the background can be pinned to the bar. Choose "Pin icons" in quick settings, or go to Settings → Bar → Tray
  icons.
- With a bar on every screen, each can show only the apps that have a window there. It is "Open apps" under Settings → Bar.
- Panels can float beside the bar, so nothing on it moves when they open. Turn on "Floating panels" under Settings → Bar.
- The preview of a player has buttons for previous, pause and next, and they reach that player and no other.
- The volume of each app is one click away: the arrow next to the volume in quick settings.
- The size of the app icons on the bar can be chosen, from 16 to 32 pixels.
- A middle click can close an app instead of opening a new window. There is a switch for it under Settings → Bar.
- The disk island can show how busy the disk is instead of the free space.
- The accent can be the one of Windows. That also follows programs with moving wallpapers when they set it.
- The brightness of a screen that shows HDR can be changed.

### Better

- Search finds files on all disks when Windows is set to index them.
- New programs show up in Start within seconds, and uninstalled ones leave it.
- A click on a notification opens what it is about when the program says where that is.
- The bar steps aside for more games, not only those from Steam.
- Another tab or another page of the settings changes only what is new, and the rest no longer blinks. Changing a colour or a size no
  longer takes you back to the top of the page.
- Icons in the notification area are sharp.
- A picture of the wallpaper stands in for the glass on Windows 10, and the icons there are no longer empty boxes. Smooth is still made
  for Windows 11.

### Fixed

- SourceTree and other programs that show their progress on the taskbar no longer crash at their start.
- Menus of icons in the background stay open, and the bar no longer covers their last entries.
- Pinned profiles of Chrome and Brave have their own icon, open, and keep their windows to themselves.
- The bar comes back over maximized windows that draw their own title bar.
- Programs that dim the screen or draw on it no longer make the bar go away.
- Alt+Tab goes to the previous window even when the pointer lies over another one.
- Turning off the bar on other screens no longer crashes Smooth when the settings are open on one of them.
- A laptop beside a bigger screen has its brightness back, and a screen that cannot be dimmed no longer dims another one.
- Events made in other time zones show at the right time. Events on weekdays stay away from the weekend, and those that give their length
  have one.
- "timer 1.5h" runs for an hour and a half, not for fifteen hours.
- A screenshot flies into the pill once, not twice.
- The preview of a colour stays in sight while you pick it.

Most of this was made by people who joined in since the last version. Thank you @yanexx01, @W4L0KI, @marotherwise, @ardakrt, @till-tus,
@AetherLapse, @usopp-sama, @VitorAf0nso, @desmonub, @juminai, @MihCWats, @samu-el, @Kukzze, @yrCodem, @uqruu8, @arex6240,
@Jnyananjan, @dlndaii, @n3vzery, @electr0x0 and everyone who wrote down what went wrong!

## 0.4.1

### Fixed

- Maximized windows end where the bar begins. The space for the bar was not kept before, so it covered their edge.
- Pinned programs like Steam and Proton VPN have their icon back, and open with a click.
- Icons of programs in the background stay in the list. Some of them, Proton VPN for one, were gone after a moment.
- Windows of programs that run as administrator come back when you click them on the bar.
- Pins keep the order they have on the Windows taskbar, also when some of the programs are open already.
- Smooth no longer closes right after its start on some versions of Windows when there are a few notifications.
- The bar no longer waits for the Windows taskbar to answer. That could make it hang, most of all on older versions of Windows 11.
- Events that repeat every month show all their dates, and "the second Tuesday" or "the last working day" are understood.

### Better

- Win+B goes to the icons of programs in the background. The arrow keys move between them, and Shift+F10 or the menu key opens their
  menu.

Most of this comes from people who found the cause or sent the fix. Thank you @sakazux, @sh-ayu, @pyrosensei, @pabloescobar-reborn,
@sivasaiboggu and @MortezaFp!

## 0.4.0

### New

- Win+V opens what you copied: texts, links, colours, files, and pictures large enough to see. Type to search, and Enter puts it
  right where you were typing. What you need often can be kept for good.
- A screenshot flies into the pill and waits there for a few seconds. Drag it into a chat or a folder, or point at it for a closer
  look and draw on it. It goes away by itself and stays in the list. If you would rather not see it, there is a switch under
  *Settings → Notifications*.
- Everything in the list can be dragged out into any program.

### Better

- The bar no longer comes out over a game or a video in full screen when the pointer gets to the edge of the screen.

## 0.3.1

### Better

- A program started from Start, from search or from the bar has the keyboard at once. Before, you often had to click into it first,
  most of all with browsers.

## 0.3.0

### New

- The menu of an app in Start and in search opens the location of its file, and uninstalls it after a question. Apps from the Store
  also have a way to their settings there.
- The menu of an app on the bar opens the location of its file too.

### Better

- Menus over a panel are frosted, so that the text under them no longer shines through.

## 0.2.0

The first version to download, and the first that can replace itself with the next one.

### New

- Smooth looks for new versions. The pill says when there is one, a click shows what is new, and one more click brings it. If the
  new version does not start, the old one takes its place again.
- Windows can be moved by dragging their preview out of the bar, also to another screen.
- The agents of T3 Code can speak up in the pill when they need an answer. It is off until you switch it on under Notifications.
- Apps found by searching can be pinned to Start.

### Better

- Alt+Tab lays windows out wider than tall, so two or three of them are next to each other.
- A bar that hides comes back faster, and spreads out from where the pointer is.
- AI limits take less room: small rings on the bar, everything else after a click.
