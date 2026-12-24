# AdHoc RemoteDesk

<p align="center">
<b>English</b> ·
<a href="docs/i18n/README.zh-CN.md">简体中文</a> ·
<a href="docs/i18n/README.zh-TW.md">繁體中文</a> ·
<a href="docs/i18n/README.ja.md">日本語</a> ·
<a href="docs/i18n/README.ko.md">한국어</a> ·
<a href="docs/i18n/README.de.md">Deutsch</a> ·
<a href="docs/i18n/README.fr.md">Français</a> ·
<a href="docs/i18n/README.es.md">Español</a> ·
<a href="docs/i18n/README.pt.md">Português</a> ·
<a href="docs/i18n/README.it.md">Italiano</a>
</p>

See and control a computer or a phone from a browser. The remote computer can run Windows, Linux, macOS or Android. You install
nothing on your side: the page runs in Chrome or Edge, on a computer, a tablet or a phone. The connection is encrypted end to end.

AdHoc RemoteDesk is your own TeamViewer or AnyDesk. It gives the same help at a distance, but no company stands in the middle.
The remote computer runs one program (a phone runs one app), and you open one page. The page and the program find each other by
themselves: in one network, over the internet, through a relay of your own, or directly.

| | TeamViewer, AnyDesk and the like | AdHoc RemoteDesk |
|:--|:--|:--|
| Who connects you | the company's servers, by the device ID | nobody: the page and the program meet directly, or through a relay you run |
| What you need to connect | an ID and a password from their service | the line that the program prints, with the token in it |
| On your device | their application | a page in Chrome or Edge, on a computer or a phone: one file, `AdHocRemoteDesk.html` |

In the picture, your device and the remote computer are each behind a router. The screen, the sound, the clipboard and files
come to you, and your keyboard, mouse, touch and microphone go to the remote computer.

![You see and control the remote computer from a browser, over the internet](docs/overview.svg)

> [!IMPORTANT]
> **AdHoc RemoteDesk is built with [AdHoc](https://github.com/AdHoc-Protocol/AdHoc-protocol), a generator of network code.
> Without AdHoc, this project would not exist.**
>
> One C# file of about 780 lines, [`RemoteDesk.cs`](RemoteDesk.cs) in the root of the repository, describes the whole network
> layer. From this file, AdHoc generates about 79 000 lines of network code in Rust and TypeScript.
>
> **Anyone can extend the protocol and add any feature in about five minutes.** See [Built with AdHoc](#built-with-adhoc).

## What it does

- **See and control.** You see the screen and use the keyboard, the mouse and touch with up to ten fingers. You see a large
  screen pixel for pixel, or zoom it with two fingers.
- **Sound both ways.** Your device plays the remote computer's sound, and the remote computer's speakers play your microphone.
  The sound is compressed (Opus), so it is clear over the internet too.
- **Clipboard both ways.** Copy text, a picture or files on one side and paste them on the other.
- **Files both ways.** Send files to the remote computer, or let the remote user pick a file for you.
- **Nobody needed there.** The program can start with Windows as a service. Then you connect after a restart, at the login
  screen, and in the prompts of Windows (UAC), with nobody at the remote computer.
- **Restart and wake.** Restart the remote computer from the page, and connect again when it is back. Wake a sleeping computer
  through another one of its network (Wake-on-LAN).
- **Privacy.** The remote computer's screen goes black for whoever sits there, and its own mouse and keyboard do nothing, while
  you work (Windows).
- **The remote user decides.** The remote user chooses what the viewers may do: control, clipboard, files, sound, microphone,
  privacy, restart.
- **Draw over the screen.** Show the remote user where to tap, instead of explaining. Your lines, rings and arrows fade by
  themselves.
- **Several at once.** Up to 8 viewers can connect to one computer, and one of them controls it. One page holds several
  computers: in tabs, in a mosaic, floating, or each in its own window.
- **Phones, both ways.** An Android phone is a remote computer like any other. You see it and control it, with its Back, Home
  and Recent apps buttons. A phone can also be your device: the page in its browser controls a computer. A row of keys gives the
  keys a phone has not (Ctrl, Alt, Win, Esc, F1-F12).
- **No company in the middle.** The page and the program meet directly, or through a relay you run. All data between them is
  encrypted ([Noise](https://noiseprotocol.org/)), and only someone with the token gets in.
- **The line by the camera.** The program also shows its line as a QR code. The page on a phone reads the code with the camera
  and keeps the computer under a name you give it. Next time, one press connects again.
- **A relay for other servers too.** On way ③, the relay can lead to Windows Remote Desktop, SSH or any other port instead of
  AdHoc RemoteDesk. Then you connect with each server's own program.

## Built with AdHoc

AdHoc RemoteDesk is possible because of [AdHoc](https://github.com/AdHoc-Protocol/AdHoc-protocol). AdHoc is a code generator
for binary protocols. You describe the network layer of a whole system in one C# file. Then AdHoc generates the network code
in the languages that you select.

AdHoc RemoteDesk has one such file, [`RemoteDesk.cs`](RemoteDesk.cs). It describes the program, the page, each message between
them and the order of the session. From this file, AdHoc generates:

- the network code of the program in Rust (the Android app uses the same code),
- the network code of the page in TypeScript,
- the binary messages, small on the wire and the same byte for byte on both sides,
- the encryption: the Noise XX handshake, the key check and the token,
- the transport: WebSocket, TCP, and the meeting at AdHoc Relay.

**Read the description of the protocol: [`RemoteDesk.cs`](RemoteDesk.cs).** It lies in the root of the repository. Its
comments explain each part, so you can read it even when you do not know AdHoc.

**Then compare it with the generated code.** Open the description and the generated code side by side. Each pack of the
description becomes a struct in Rust and a class in TypeScript, with the same fields and the same comments:

| In `RemoteDesk.cs` | In Rust, for the program | In TypeScript, for the page |
|:--|:--|:--|
| The pack `Viewer.Hello`, the login | [`viewer_hello.rs`](host/protocol/gen/__/viewer_hello.rs) | [`Viewer_Hello.ts`](viewer/protocol/gen/__/Viewer_Hello.ts) |
| All the packs | [`host/protocol/gen/__/`](host/protocol/gen/__/) | [`viewer/protocol/gen/__/`](viewer/protocol/gen/__/) |
| The connection `Session` and its states | [`host/protocol/gen/session/`](host/protocol/gen/session/) | [`viewer/protocol/gen/Session/`](viewer/protocol/gen/Session/) |
| The runtime of AdHoc: sockets, WebSocket, Noise, the relay | [`host/protocol/lib/`](host/protocol/lib/), [`host/src/lib_extra/`](host/src/lib_extra/) | [`viewer/protocol/lib/`](viewer/protocol/lib/) |

| Part | Lines | Who writes it |
|:--|--:|:--|
| `RemoteDesk.cs`, the description of the network layer, with its comments | about 780 | a person |
| The network code in Rust and TypeScript | about 79 000 | AdHoc |
| The screen, the sound, the input and the page | about 25 000 | a person |

Without AdHoc, a person writes the network code two times, in Rust and in TypeScript. Then the person keeps both in step at each
change, because one wrong byte breaks the connection. With AdHoc, a change is a few lines in the description, and AdHoc
generates the code for both sides again.

### Add a feature in five minutes

Anyone can extend the protocol and add the feature that they need, in about five minutes. You write no network code by hand.
For example, these are all the steps to let the page send a short note to the program:

1. **In [`RemoteDesk.cs`](RemoteDesk.cs)**, add a class for the message to the side that sends it. The page sends the note,
   so the class goes into `Viewer`:

   ```csharp
   public class Note { [D(+256)] string text; }
   ```

2. **In the same file**, add the name `Viewer.Note` to the list of the session state `Working`. Then the page can send the
   message while the session is open.
3. **Generate the code again** with AdHocAgent: see [Generate the protocol code again](#generate). AdHoc writes the new code
   for both sides.
4. **Send the message on one side, and take it on the other.** The page calls `send_Viewer_Note`. The program adds its
   handler to `on_receive_d::Viewer_Note`.

The message goes in binary and encrypted, and both sides check its size (at most 256 characters in `text`).

**Do you build a networked program of your own?** Describe its network layer in one file, and let
[AdHoc](https://github.com/AdHoc-Protocol/AdHoc-protocol) write the code.

## Contents

| Section | What is in it |
|:--|:--|
| [Quick start](#quick-start) | Download and install.<br>Control a computer, a phone, or from a phone |
| [The first start](#the-first-start) | What the remote user allows at the first start, on each system |
| [Settings of the program](#settings-of-the-program) | What the viewers may do.<br>Start with Windows: connect with nobody there |
| [How to connect](#how-to-connect) | Which way is yours.<br>Each way step by step, with pictures |
| [When you connect](#when-you-connect) | Encryption, the key, the token |
| [Your computers](#your-computers) | The phone reads the line's QR code.<br>The page keeps computers by name: one press connects |
| [In a session](#in-a-session) | The bar, drawing, several viewers, several computers |
| [Android](#android) | A phone as the remote computer, what to allow on it, a phone as your device |
| [Program options](#program-options) | Options for a console, a script or a service |
| [Safety](#safety) | Who can get in, and what is kept where |
| [When something goes wrong](#when-something-goes-wrong) | What the page and the program say, and what to do |
| [Limits](#limits) | What does not work, and where |
| [Building](#building) | For developers |
| [License](#license) | The license of the product |

## Quick start

### Download

Download the files that you need from the [latest release](../../releases/latest):

| For | File |
|:--|:--|
| The remote computer with Windows | [`adhoc-remotedesk-windows-x64.zip`](../../releases/latest/download/adhoc-remotedesk-windows-x64.zip) |
| The remote computer with 32-bit Windows | [`adhoc-remotedesk-windows-x86.zip`](../../releases/latest/download/adhoc-remotedesk-windows-x86.zip) |
| The remote computer with Windows on ARM | [`adhoc-remotedesk-windows-arm64.zip`](../../releases/latest/download/adhoc-remotedesk-windows-arm64.zip) |
| The remote computer with Linux | [`adhoc-remotedesk-linux-x64.tar.gz`](../../releases/latest/download/adhoc-remotedesk-linux-x64.tar.gz) |
| The remote computer with macOS, Apple silicon | [`adhoc-remotedesk-macos-arm64.tar.gz`](../../releases/latest/download/adhoc-remotedesk-macos-arm64.tar.gz) |
| The remote computer with macOS, Intel | [`adhoc-remotedesk-macos-x64.tar.gz`](../../releases/latest/download/adhoc-remotedesk-macos-x64.tar.gz) |
| The remote phone or tablet with Android 10 or later | [`AdHocRemoteDesk.apk`](../../releases/latest/download/AdHocRemoteDesk.apk) |
| Your device: a computer, a tablet, a phone | [`AdHocRemoteDesk.html`](../../releases/latest/download/AdHocRemoteDesk.html): the page, in one file |

Unpack the program into a folder of its own. The encryption library beside the program is a part of the program, so do not move
the library away. The release also has `SHA256SUMS.txt`, with the SHA-256 of each file, to check a download. You can also build
all the files yourself, see [Building](#building).

Do you need only Windows Remote Desktop, SSH or another port through a relay, without AdHoc RemoteDesk? Then the small
[AdHoc Relay](https://github.com/AdHoc-Protocol/AdHocRelay#any-port-of-the-server) scripts do that alone, and you install
nothing else. The program `adhoc-remotedesk` can do the same too: see [The relay for other servers](#relay).

<a id="macos-not-opened"></a>
On macOS, `adhoc-remotedesk` downloaded with a browser does not start with a double click: macOS shows **"adhoc-remotedesk" Not Opened: Apple could not verify "adhoc-remotedesk" is free of malware**.

<details>
<summary>macOS: how to start the program</summary>

The browser marks each file that it downloads. macOS opens a marked program only when the program is signed with an Apple
Developer ID. But `adhoc-remotedesk` is not signed.

The simplest way is to download the program with Terminal, not with a browser. `curl` does not mark what it downloads, so macOS
does not stop the program. One line downloads the program, unpacks it and starts it:

- Apple silicon (M1, M2 and later):

  ```bash
  mkdir -p ~/adhoc-remotedesk && cd ~/adhoc-remotedesk && curl -L https://github.com/AdHoc-Protocol/AdHocRemoteDesk/releases/latest/download/adhoc-remotedesk-macos-arm64.tar.gz | tar -xz && ./adhoc-remotedesk
  ```

- Intel:

  ```bash
  mkdir -p ~/adhoc-remotedesk && cd ~/adhoc-remotedesk && curl -L https://github.com/AdHoc-Protocol/AdHocRemoteDesk/releases/latest/download/adhoc-remotedesk-macos-x64.tar.gz | tar -xz && ./adhoc-remotedesk
  ```

To start the program next time, type `~/adhoc-remotedesk/adhoc-remotedesk` in Terminal. Or double-click `adhoc-remotedesk` in
the `adhoc-remotedesk` folder of your home folder. The same line again updates the program to the latest version.

If you already downloaded the program with a browser, press **Done** in the message. Then use one of these ways:

- Remove the mark from the program's folder. This removes the mark from the program and its library at once. In Terminal, type
  `xattr -dr com.apple.quarantine ` with a space at the end, drag the program's folder into the window and press **Return**:

  ```bash
  xattr -dr com.apple.quarantine ~/Downloads/adhoc-remotedesk-macos-arm64
  ```

- Or, without Terminal, open System Settings > Privacy & Security. At the bottom, at **"adhoc-remotedesk" was blocked**, press
  **Open Anyway** and type your password. Then macOS can stop the encryption library in the same way: do the same once more for
  the library.

❌ On recent macOS, a right click and **Open** no longer lets a program through.

</details>

### Install

The files of [Download](#download) run as they are, so an installer is not needed. Each system also has an installer or a script
that puts the program in place and starts it with your session. The sources of them are in the [`packaging`](packaging) folder.

**Windows.** Download `adhoc-remotedesk-windows-x64-setup.exe` and run it as an administrator. For 32-bit Windows, use
`adhoc-remotedesk-windows-x86-setup.exe`. For Windows on ARM, use `adhoc-remotedesk-windows-arm64-setup.exe`. The installer is
not signed, so SmartScreen can show **Windows protected your PC**: press **More info**, then **Run anyway**. The installer:

- copies the program and its library to `C:\Program Files\AdHoc RemoteDesk` and adds a Start menu entry. The entry asks for
  administrator rights at each start, because the program keeps its key beside itself;
- adds a Windows Firewall rule for TCP and UDP port `8765` on private and domain networks. Windows asks about the firewall only when a
  user starts the program. A service gets no question, so it needs the rule;
- on request, makes the service ([Start with Windows](#start-with-windows)).

The uninstaller removes the program, the service and the rule. It keeps the key and the settings. Press **Yes** when it asks
whether to delete them too. To change the port of the rule, run `firewall.ps1` from the program's folder as an administrator,
for example `powershell -ExecutionPolicy Bypass -File firewall.ps1 -Action Add -Port 9000`.

For a silent install or uninstall, use these options. `/TASKS` names the tasks to run: `firewall`, `service`, `elevate`,
`desktopicon`.

```text
adhoc-remotedesk-windows-x64-setup.exe /VERYSILENT /SUPPRESSMSGBOXES /NORESTART /TASKS="firewall,service"
"C:\Program Files\AdHoc RemoteDesk\unins000.exe" /VERYSILENT /SUPPRESSMSGBOXES /NORESTART /PURGE
```

`/PURGE` deletes the key and the settings too. Do not use `/DIR`: the service always runs from
`C:\Program Files\AdHoc RemoteDesk`.

**Linux.** On Debian and Ubuntu, download `adhoc-remotedesk-linux-x64.deb` and install it. Then start the program, or turn on
its service:

```bash
sudo apt install ./adhoc-remotedesk-linux-x64.deb
adhoc-remotedesk
systemctl --user enable --now adhoc-remotedesk
```

The service is a service of the user, not of the system. It starts with your graphical session, because the program captures the
screen and the input of that session. A service of the system has no session and cannot do it. On a computer where nobody sits,
turn on the automatic login of the desktop. The line to give out is in `journalctl --user -u adhoc-remotedesk`. Put the
[options](#program-options) in `~/.config/adhoc-remotedesk/options`, on one line, such as
`ADHOC_OPTIONS=--relay Tr7kQ2xZp4Lm9sWd>router.example.org:40000>`. The program keeps its key and settings in
`~/.local/share/adhoc-remotedesk`. For other distributions, unpack `adhoc-remotedesk-linux-x64.tar.gz` and run `./install.sh`
in its folder. It installs for you, or for all users with `sudo`. It turns the service on only with `--enable`.

**macOS.** Unpack `adhoc-remotedesk-macos-arm64.tar.gz` (or `-x64`, for Intel) and run `./install.sh` in its folder. It
puts the program in `~/Library/Application Support/AdHoc RemoteDesk` and adds an agent that starts at login. It starts the
agent only with `--enable`. The first start needs the permissions of
[The first start](#the-first-start): **Screen Recording** and **Accessibility**.

### Control a computer

These steps connect you when the remote computer and your device are in one home or office.

1. **On the remote computer**, double-click `adhoc-remotedesk` (`adhoc-remotedesk.exe` on Windows). The program opens its window
   and asks how you will connect.
2. **On the remote computer**, press the number of the way: **1** for one home or office. The key alone is the answer, so do not
   press **Enter** after it.

   ```text
    🧭 How will the viewer reach this computer?

       1  🏠  From this network   the same home or office
       2  🌍  From the internet   this computer or its router has a public address
       3  🤝  Relay               AdHoc Relay on a router of yours
       4  ⚡  Direct              nothing to set up

    Press 1, 2, 3 or 4 › 1  🏠 From this network
   ```

   The program shows the line in a frame and puts it in the clipboard. The line holds all that the page needs: the address, the
   port and, after `/`, the token.

   ```text
    📨 Send this line to whoever connects:
       ╭───────────────────────────────────────────────────╮
       │  192.168.1.20:8765/K7QM2XHP9RTA4WZD8CNE-24NDRCK9  │
       ╰───────────────────────────────────────────────────╯
    📋 It is in your clipboard already: just paste it into a message.
    📷 Or scan it with a phone: 📷 beside the field of the line on the page.
       (the QR code of the line, dark on light)

    👀 Waiting for whoever connects…
    ✅ Anna from 192.168.1.30 is in and controls · 1 watching
   ```

3. **On the remote computer**, paste the line into a message and send it to whoever connects.
4. **On your device**, open `AdHocRemoteDesk.html` in Chrome or Edge.
5. **On your device**, press the number that the remote computer pressed, here **1**.
6. **On your device**, paste the line, as it came, into the field on the arrow from the remote computer. This field has the
   label **Its line comes to you: paste it here**.

   The page connects at once, and you press nothing more. A line that you type by hand connects when you press **Enter**.

After you paste the line, the page looks like this:

![Way 1 on the page: the line is pasted, and the page reaches the remote computer in the same network](docs/page-1-ready.svg)

The picture shows what happens on the way that you chose. It draws your computer, the remote computer, their routers and what
is between them: a house for one network, or a cloud for the internet. The colors show the state of each part:

- **Orange**: the page waits for this part.
- **Blue**: this part is on its way, and light runs along its path.
- **Green**: this part is done, and pulses run both ways along its path.
- **Pale**: this part broke, and its pulse stops. The words beside it say what to check.

Ways ②, ③ and ④ in [How to connect](#how-to-connect) show their own pictures. On the page, under the picture, **What happens, in detail**
opens the log of each step: the addresses, the times and the STUN servers' answers.

❌ The address alone is not enough, because without the token the remote computer lets nobody in. Send the whole line, or both
the address and the token.

The program's window remembers your answer, so next time **Enter** is enough. On way ③ you paste the relay line only once: the
one line that the AdHoc Relay page copies, such as `Tr7kQ2xZp4Lm9sWd👉router.example.org:40000👉`. After that, the program offers
it again. The program keeps what it remembers in `adhoc-remotedesk.settings`, beside the program. The window stays open while
the program runs, and closing the window stops the program.

That is all when both are in one home or office. From another network, see [How to connect](#how-to-connect), which explains
four ways.

### Control a phone

1. **On the phone**, install `AdHocRemoteDesk.apk` and open it. Android asks once to allow apps from this source.
2. **On the phone**, pick the way, as on a computer, and press **Show this screen**.
3. **On the phone**, in the Android window, pick **the entire screen**, then press **Start**.
4. **On the phone**, send the line to whoever connects. The line is in the phone's clipboard at once, and **Share** under the
   line gives it to a messenger.
5. **On your device**, open the page, press the number of the way and paste the line. You see the phone's screen.
6. **On the phone, once**, the remote user allows two things in the phone's settings. Then you can control the phone and draw
   over it. See [What to allow on the phone](#what-to-allow-on-the-phone).

### Control from a phone

Open `AdHocRemoteDesk.html` in Chrome on your phone or tablet, and paste the remote computer's line, as on a computer.

If you are beside the remote computer, the phone can read the line with its camera:

1. **On your phone**, press **📷 Scan** beside the field for the line.
2. **On your phone**, point the camera at the QR code that the program shows under its line.
3. **On your phone**, the page asks **Which computer is it?**: type a name. The page keeps the computer under this name, see
   [Your computers](#your-computers).

On a phone, the bar fits the narrow screen, your fingers work as touch, and two fingers zoom. See
[A phone as your device](#a-phone-as-your-device).

## The first start

On some systems, the remote user must allow screen sharing at the first start. Android asks again at each start:

| System of the remote computer | What the remote user does |
|:--|:--|
| Windows | Nothing.<br>When Windows asks whether `adhoc-remotedesk` may receive connections, allows it |
| Linux with X11 | Nothing |
| Linux with Wayland | Allows sharing the screen and the input in the desktop's dialog.<br>The program remembers the answer |
| macOS | Turns on **Screen Recording** and **Accessibility** for the program in System Settings > Privacy & Security.<br>Then starts the program again |
| Android | Allows showing the screen at each start, because Android asks every time.<br>Once: turns on control in the accessibility settings, and lets the app display over other apps for the marks that you draw |

## Settings of the program

In the program's window, at the first question, press **5** for the settings. Press a number to switch an item on or off, or
**9** for a new token. Press **Enter** to go back. The program keeps the settings and the token in `adhoc-remotedesk.settings`,
beside the program.

```text
 ⚙️ What the viewer may do:
    1  ✅  Control: the keyboard, the mouse, touch
    2  ✅  Clipboard: text, pictures and files both ways
    3  ✅  Files both ways
    4  ✅  Hear the sound of this computer
    5  ✅  Speak through the speakers of this computer
    6  ✅  Privacy: this screen black, this mouse and keyboard off
    7  ✅  Restart this computer
    0  ⛔  Browse: the disks and folders of this computer - to list, to take files from, to drop files into
    m  ⛔  Change: rename, move, copy and delete (to the trash) the files of this computer - needs Browse
    f  📜  File activity: every file the viewers touch is a line with its time; while the program runs, F shows them again
    8  ⬜  Start with Windows: a service lets you in after a restart and at the login screen, nobody there
    9  🔑  New token: the lines given before let nobody in
 Press a key · Enter: back ›
```

**What the viewer may do (1-7).** What the remote user switches off (⛔), the program refuses, and the page does not offer. With
**1** off, you only watch. From a console or a script, `--deny` does the same (see [Program options](#program-options)). If the
service runs the program, it takes a change when you turn it off and on again with **8**.

**Browse (0).** This item is off at first. When it is on, a viewer that controls the computer can use the file panel of the page:
it opens the disks and folders of the computer, makes a folder, takes files and folders from it, and chooses the folder for the
files that it sends. Browse works only when item **3** is on. The program reads and writes with the rights of the user at the
console. From a console or a script, `--allow browse` does the same.

**Change (m).** This item is off at first. When it is on, a viewer that controls the computer can also rename, move, copy and
delete the files and folders that it sees in the file panel. Change works only when **Browse** is on, and the menu says so when it
is not. Delete puts the item into the trash of the user at the console and never deletes it for good. From a console or a
script, `--allow browse,modify` does the same.

<a id="file-activity"></a>
**File activity (f).** The program prints one line for each file event, in English in every language: the time (hours,
minutes, seconds), the viewer, the full path, the size and the result. The events are: a folder listed, a file received, a
file sent, a folder made, an item renamed,
moved, copied or deleted, a paste of files, and each refusal. When a viewer leaves, or stops to control the computer, the
program prints the sum of its file activity: how many folders, files and bytes, and how many refusals. The program keeps the last
5000 lines. Press **f** in this menu, or **F** while the program runs, to print them again. A name that a viewer chose is shown
cleaned: a control character, a character that turns the text around, and a line break show as a replacement character, so a
name cannot make a false line. The program writes these lines in its window only. The service of Windows has no window, so the
lines are lost there, and the program keeps no file of them. Under the service, the log of the service has the other news.

<a id="start-with-windows"></a>
**Start with Windows (8), Windows only.** The program becomes a service of Windows. Then:

- It starts with Windows, before anyone logs in, and starts again by itself if it stops.
- You see and control the login screen and the prompts of Windows (UAC). **Ctrl+Alt+Del** in the ⋯ menu works too.
- It uses the token that the program keeps, so the line stays the same from one start to the next.
- You can restart the remote computer from the page and connect again when it is back, with nobody there.

To turn it on:

1. **The remote user** chooses the way first (**1**, **2**, **3** or **4**) and starts the program once. The service starts it
   that way.
2. **The remote user** presses **5**, then **8**, and confirms in the prompt of Windows.
3. **The program** copies itself into `C:\Program Files\AdHoc RemoteDesk` and makes the service there. It shows the line, and
   puts it in the clipboard.
4. **The remote user** sends you the line once. It stays the same after a restart.

To turn it off, press **5**, then **8** again. The service writes what it does in `adhoc-remotedesk-service.log`, in
`C:\Program Files\AdHoc RemoteDesk`.

✅ The line stays the same after a restart on way ③ with a [fixed port](#way-3), on way ①, and on way ② when the address does not
change.

❌ Way ④ with two lines needs somebody at the remote computer to paste the page's line, so it does not work with nobody there.

<a id="new-token"></a>
**New token (9).** The program makes its token at the first start and keeps it, so the token in the line does not change. Press
**9** when the lines given before must no longer let anybody in. The program makes a new token, and it shows the new line at its
next start. If the service runs the program, turn the service off and on again with **8**.

## How to connect

There are four ways to connect. The way that works for you depends on where the remote computer and your device are. Find your
case in this table:

| Way | When to use it | What to set up | The line you paste on the page |
|:--|:--|:--|:--|
| [1️⃣ The same network](#way-1) | Both devices are in one home, one office, or on one Wi-Fi | Nothing | `192.168.1.20:8765/K7QM2XHP9RTA4WZD8CNE-24NDRCK9` |
| [2️⃣ From the internet](#way-2) | The remote computer has a public address, or its router forwards a port to it | A forwarded port | `203.0.113.7:8765/K7QM2XHP9RTA4WZD8CNE-24NDRCK9` |
| [3️⃣ Through AdHoc Relay](#way-3) | Both devices are behind NAT, and nobody can forward a port | A relay, once | `router.example.org:41933/K7QM2XHP9RTA4WZD8CNE-24NDRCK9` |
| [4️⃣ Direct](#way-4) | Both devices are behind NAT, and you have no relay | Nothing | `203.0.113.7:8765/K7QM2XHP9RTA4WZD8CNE-24NDRCK9` when the remote computer's router opens a port.<br>Else `rd1a.…`, the program's answer to your page's line |

On ways ①-③, and on way ④ with one line, your device dials the remote computer. On way ④ with two lines, the page and the
program reach for each other.

Every way needs the token. On ways ①-③, and on way ④ with one line, the token is in the line, after `/`. Paste the whole line on
the page, exactly as the program printed it. On way ④ with two lines, the program's answer carries the token.

The phone app offers the same four ways, as tiles. The steps are the same, but on the phone the remote user taps
**Show this screen** instead of starting the program. The app puts the line in the phone's clipboard, and **Share** sends it too.

✅ You may want to connect later, hours or days after you get the line. Then the remote computer must stay on, with the program
running. While the program runs, it keeps the computer from sleeping by itself. The screen can go dark, and that does not stop
the program. A sleep asked by hand, or a closed lid, still puts the computer to sleep, and a sleeping computer lets nobody in:
[Wake-on-LAN](#your-computers) can wake it.

<a id="way-1"></a>

### 1️⃣ The same network

Use this way when your device and the remote computer are in the same network: one home, one office, or one Wi-Fi.

1. **The remote user** starts `adhoc-remotedesk` and presses **1**. The program prints the line for this network and puts it in
   the clipboard, for example `192.168.1.20:8765/K7QM2XHP9RTA4WZD8CNE-24NDRCK9`.
2. **The remote user** sends you the line. The token is in it.
3. **You** press **1** on the page and paste the line into the field on its arrow. The page connects.

If the remote computer is in several networks (a cable and Wi-Fi, or a VPN), the program prints its address in one
of them. To find its address in another network:

- **Windows**: run `ipconfig` in a terminal and find the line `IPv4 Address`, such as `192.168.1.20`.
- **Linux**: run `ip -4 addr` and find the `inet` line of the Wi-Fi or the cable.
- **macOS**: open System Settings > Network > the connection in use > Details.

If your device is in that other network, the remote user puts that address in the line, in place of the printed one.

✅ When Windows asks whether `adhoc-remotedesk` may receive connections, the remote user allows it for private networks.

❌ A guest Wi-Fi often keeps its devices apart: use the main Wi-Fi.

<a id="way-2"></a>

### 2️⃣ From the internet

Use this way when the remote computer can be reached at a public address. This can be the computer's own address, as a rented
server has. Or it can be the address of its router, which passes port 8765 on to the computer.

1. **On the remote computer's router**, open its web page (usually `http://192.168.1.1`). Forward TCP port `8765` to the remote
   computer's address, such as `192.168.1.20`. The menu is called Port Forwarding, Virtual Servers or NAT.
2. **Find the public address.** The router shows it on its status page. Or open any "what is my IP" site on the remote computer.
3. **The remote user** starts `adhoc-remotedesk`, presses **2**, and allows the program in the firewall, for public networks too.
4. **The program** asks a STUN server for the public address. Then it prints the line with that address and puts the line in the
   clipboard.
   If no answer comes, the program prints the line with `<public address>` in it. The remote user puts the address from step 2
   in its place: `203.0.113.7:8765/K7QM2XHP9RTA4WZD8CNE-24NDRCK9`.
5. **The remote user** sends you the line.
6. **You** press **2** on the page and paste the line into the field on its arrow. The page connects.

✅ A server with a public address needs no router. Only port 8765 must be open in its firewall.

If the remote computer's router does not let the page in, the page marks the remote computer as not reached. It asks
`not reached: is the port forwarded on its router, and its address public?`

![Way 2: the remote computer's router does not let the page in, and the page says what to check](docs/page-2-broken.svg)

❌ Sometimes the provider gives the router no public address of its own (CGNAT). Then the address on the router's page differs
from the address that "what is my IP" shows, and forwarding cannot work. Use way ③.

<a id="way-3"></a>

### 3️⃣ Through AdHoc Relay

Use this way when both the remote computer and your device are behind NAT, and nobody can forward a port. Neither device needs
a public address or a forwarded port. Both only need to reach a relay: an OpenWrt router or a Linux server with
[AdHoc Relay installed](https://github.com/AdHoc-Protocol/AdHocRelay#install). The relay brings the two devices together.

**What you need: a relay line.** The relay's owner gives the remote user one line with everything that the program needs:

- the relay's password, or a key,
- the relay's address,
- the relay's port of requests.

For example, `Tr7kQ2xZp4Lm9sWd👉router.example.org:40000👉`. On the router, the AdHoc Relay page copies the line: **Ports**, then
**Copy**. On a Linux computer, `sudo adhoc-relay lines` prints it.

The program accepts any [AdHoc Relay line](https://github.com/AdHoc-Protocol/AdHocRelay#the-lines). The first form is
**① A port given at each start**, for a relay whose address does not change:

```text
Tr7kQ2xZp4Lm9sWd👉router.example.org:40000👉
```

With this line, the program binds a port with the password at each start. As a result, the line that it sends you,
`router.example.org:41933/…`, is different at each start.

**A dynamic port or a fixed port.** The relay gives the program its port of meeting in one of two ways:

- **A dynamic port**: the relay line has the relay's password. The program gets a new port at each start, so the remote user
  sends you a new line each time.
- **A fixed port**: the relay line has the key of a [fixed port](https://github.com/AdHoc-Protocol/AdHocRelay#fixed-ports), which
  the relay's owner gives. The program gets the same port at every start, so the line stays the same. You connect to that port
  again and again, and always reach the same computer.

✅ Use a fixed port with the program [started by Windows as a service](#start-with-windows). Then you can restart the remote
computer and connect again with nobody there. After the restart, the service starts the program, and the line is the same.

<details>
<summary>Other forms of the relay line, and its rules</summary>

**② A [fixed port](https://github.com/AdHoc-Protocol/AdHocRelay#fixed-ports)**, the same form with the key of that port:

```text
Fx2pL8wNq7Rk3mZa👉router.example.org:40000👉
```

The program binds with the key at the port of requests, and the relay answers with the port of that key. As a result, the line
that the program sends you, `router.example.org:41000/…`, has the same address and port at every start. The key of a
[user](https://github.com/AdHoc-Protocol/AdHocRelay#users) goes in the same place, instead of the password.

**③ The relay's address [changes](https://github.com/AdHoc-Protocol/AdHocRelay#a-relay-whose-address-changes)**:

```text
Tr7kQ2xZp4Lm9sWd🌐Rk8mP2qLx3Vb7NtY👉198.51.100.9:40000🌐40000👉
```

Here 🌐 comes after the password instead of 👉. It tells the program to read the relay's address:

- Between the 🌐 signs: a read key, 👉, and the relay that keeps the address, with its port. You can also paste there the line
  that the relay of a fixed address gave for this relay, as it is: `✏️Wk3vB9xQm5Tz2Lpe👀Rk8mP2qLx3Vb7NtY👉198.51.100.9:40000`.
  The program keeps the read key and the relay, and leaves out the write key.
- After the last 🌐: the relay's port of requests, 40000.

💡 When you give the relay by its address alone, the program shows this form once, under the line that it sends you, with
the port of requests filled in.

The program reads the address at 198.51.100.9, port 40000. It reads the address again every 30 seconds and follows it. When the
line names several relays that keep the address, each between its 🌐 signs, the program asks them in turn.

The line that it sends you does not change when the address changes:

```text
🌐Rk8mP2qLx3Vb7NtY👉198.51.100.9:40000🌐41933👉/K7QM2XHP9RTA4WZD8CNE-24NDRCK9
```

At each connect, the page reads the address at 198.51.100.9 over HTTP, and then connects to it at port 41933. For this, the
relay that keeps the address must answer over HTTP: on that relay, **Settings > Ports > Reads over HTTP**
([A read from a browser](https://github.com/AdHoc-Protocol/AdHocRelay#a-read-from-a-browser)). This is off by default. The
program makes one read over HTTP before it shows the line. When no relay answers, the line is `<its address now>:41933/…`, and a
new line comes when the address changes. The program tells you how to keep one line.

With the key of a fixed port instead of the password, the port in the line is 41000, at every start.

✗ A page that comes over HTTPS cannot read over HTTP. For such a page, the program shows a second line, with the address now.

**The rules of the line.** The relay line has one form for every program that accepts it: this program, the AdHoc Relay server
scripts, and any other program. Each program reads the line the same way:

- A password or a key is 16 letters and digits.
- The relay is a name or an IPv4 address.
- A port is 1…65535, with no zeros in front. When the line names no port, the port is 40000.
- You can leave out the 👉 at the end.
- You can type 👉 and 🌐 as `>` and `@`, as the cases of `lines.tsv` are written. The program keeps and shows the emoji.

All the cases are in [`docs/lines.tsv` of AdHoc Relay](https://github.com/AdHoc-Protocol/AdHocRelay/blob/main/docs/lines.tsv).
`host/src/lines.tsv` is a copy of that file, and the program reads each case as the file says. The meeting itself comes from the
AdHoc runtime that the protocol is generated with (`host/protocol/lib/network/TCP/relay.rs`). For the same keys, the program
sends the relay the same bytes as [`docs/vectors.tsv`](https://github.com/AdHoc-Protocol/AdHocRelay/blob/main/docs/vectors.tsv)
shows.

</details>

**The steps:**

1. **The remote user** starts `adhoc-remotedesk` and presses **3**.
2. The program asks what the relay leads to. **The remote user** presses **1**, AdHoc RemoteDesk. For **2** (Windows Remote
   Desktop) and **3** (another port), see [The relay for other servers](#relay).
3. The first time, the program asks for the relay. **The remote user** pastes the relay line, as its owner gave it.
4. **The program** shows a line for you, puts it in the clipboard, and at once waits for you.
5. **The remote user** sends you the line, with the token in it, by chat or mail.
6. **You** press **3** on the page and paste the whole line, as it came, into the field on its arrow. The page connects.

In step 3, after the remote user pastes the relay line, the program asks nothing else. The program remembers the line, so next
time **Enter** is enough. In step 4, the program shows this:

```text
 📨 Send this line to whoever connects:
    ╭──────────────────────────────────────────────────────────╮
    │  router.example.org:41933/K7QM2XHP9RTA4WZD8CNE-24NDRCK9  │
    ╰──────────────────────────────────────────────────────────╯
 📋 It is in your clipboard already: just paste it into a message.

 👀 Waiting for whoever connects…
```

While the page connects, it draws the path of the connection: up to the relay through the internet, and down again to the
remote computer:

![Way 3 on the page: the line goes up to the relay through the internet and down again to the remote computer](docs/page-3-connecting.svg)

**Where the data goes.** First, the page and the program meet at the relay. The data passes the relay in its kernel, like a
forwarded port. Then the page and the program try to meet directly, past the relay. They do it as on [way ④](#way-4), but they
send their two lines in the encrypted session, so nobody sends lines by hand:

- When they meet, the session moves to the direct way, and the relay carries nothing.
- When they cannot meet, for example behind two symmetric NATs, the session stays on the relay.
- When 2 meetings of this page, or 8 meetings of all pages, are on their way, the program starts no new one, and the session stays
  on the relay.
- When the direct way breaks, the page connects through the relay again and tries the direct way again.
- While the session is on the direct way, the pointer and the sound can go as datagrams: see [The datagram
  channel](#way-4-datagrams).

The bar of the page shows the way now: **Direct** or **Through the relay**.

✅ The remote user sends the line in a private message, because whoever has the line can try the token in it.

**Other ways to give the relay.** The remote user can also type only the relay's address. Then the program asks for the
password or the key (16 characters). From a console or a script, use this command:

```text
adhoc-remotedesk --relay 'Tr7kQ2xZp4Lm9sWd👉router.example.org:40000👉'
```

Put the relay line in quotes. Without quotes, a `>` typed for 👉 is a shell redirect. Use single quotes in PowerShell and in the
Linux and macOS shells, and double quotes in `cmd`.

On the phone, paste the relay line into the relay field. The app moves the password or the key to its own field.

**How long the line works.** The line works as long as the program runs: days or weeks, even with nobody at the remote computer.
After its start, the program needs nothing more, and nobody needs to press anything there.

While the program waits, it holds a port at the relay (it binds the port) and keeps the port open with knocks (small packets).
After each meeting, the program knocks again at once and waits at the same port. If the connection breaks, the page dials the
same line again and meets the remote computer there. A second viewer uses the same line too.

These things end the line, or give a new one:

- **The program stops, or the remote computer sleeps.** The relay keeps the port for a minute after the last knock (the AdHoc
  Relay setting Hold, `wait`). Then it gives the port to others. The program keeps the computer from sleeping by itself, but a
  sleep asked by hand, or a closed lid, still puts it to sleep.
- **The relay restarts, or its password changes.** The program binds again by itself, with the same id (8 random bytes that it
  picks at its start). If the relay did not give the port to anybody else meanwhile, the line stays. If it did, the program prints
  a new line.
- **The program starts again.** A new start gets a new port, and so a new line. But when the program starts again as
  administrator, it binds with the same id and keeps the port and the line. With a fixed port, the line stays at a new start too.

When the program prints a new line, it also puts the line in the clipboard. The remote user sends the new line to you again.

<details>
<summary>When the program binds again by itself</summary>

These changes do not end the line, because the program binds again with the same id:

- **The relay's address changes**, and the relay line reads the address. The program reads the address again every 30 seconds,
  binds at the new address with the same id, and gets the same port there. The line with 🌐 stays the same: the page reads the
  new address by itself. A line with the address in it changes: the program prints the new line and puts it in the clipboard
  again, and the remote user sends it to you again.
- **The remote computer's address changes.** The relay refuses a knock from an address that the port was not bound from. Then the
  program binds again at once, with the same id, and gets the same port.
- **A regular bind.** The program binds again as often as the relay says (every 30 minutes by default). It also binds again when
  the port refuses it three times in a row.

</details>

<details>
<summary>How the meeting works, step by step</summary>

| Step | Who | What happens |
|:--|:--|:--|
| | The remote user | Starts `adhoc-remotedesk` and presses **3**. The first time, pastes the relay line: the relay, its password and address in one line |
| ① | The program | Binds a port at the relay's port of requests. It sends the id of its key, its own id (8 random bytes of this start), and 8 bytes of HMAC. The key makes the HMAC of the two ids and of the address that the relay sees the program at.<br>The key itself is never sent.<br>The relay answers with a port that nobody else holds (`41933` in the line), given to that id. Or it answers with the fixed port of the key.<br>The answer also says how often to knock, how long one try of dialing is, and how often to bind again. The key signs the answer, and the program does not accept an answer without that signature |
| ② | The program | Prints the line and puts it in the clipboard |
| ③ | The program | Knocks at the port every 20 seconds, even while it dials. A knock is 16 bytes of HMAC of the id, the port and the address, made again at each bind.<br>From then on, the program dials the port: one try of up to 31 seconds after another.<br>It dials and knocks from one source port, at the times that the relay gave. Because the program dials out, its own NAT lets the answer in.<br>Only the address that knocked can wait at the port (from that source port, when its NAT keeps the port). A stranger who finds the port, or a viewer behind the same NAT, never takes the program's place |
| ④ | The remote user | Sends you the line, with the token in it, by chat or mail |
| ⑤ | You | Press **3** on the page and paste the whole line, as it came, into the field on its arrow. The page connects |
| ⑥ | The relay | Joins the two attempts into one connection, in its kernel. From then on, it passes the data like a forwarded port |
| ⑦ | The page and the program | Check the key and the token, then show the screen: see [When you connect](#when-you-connect). The relay reads nothing, because the data is encrypted between the page and the program |
| ⑧ | The page and the program | Send their lines of WebRTC to each other in the session and try to meet directly. When they meet, the page logs in again on the direct way and leaves the relay. When they do not meet, the session stays on the relay |

The [AdHoc Relay README](https://github.com/AdHoc-Protocol/AdHocRelay#how-it-works) shows how the relay lets the connection
through both NATs.

</details>

<details>
<summary>Why AdHoc Relay, and not a TURN server or a VPN</summary>

| | A TURN server or a VPN | AdHoc Relay |
|:--|:--|:--|
| Forwarded ports at the homes | None | None |
| The video on its way | A program in the middle receives it and sends it again | The relay's kernel passes it, like a forwarded port. No program stands in between |
| Load on the middle | High: every byte | As for a forwarded port: one record per connection, and nothing is copied. A weak router carries many connections |
| What the middle needs | A server sized for the traffic | A small Linux server, or the OpenWrt router of a home with a public address |
| Speed | The relay's program can be the slowest part | Only the network to the relay and from it counts. Nothing waits for a program |

</details>

<a id="relay"></a>

#### The relay for other servers

The relay can also lead to another server on the remote computer or in its network, instead of AdHoc RemoteDesk. For example,
it can lead to Windows Remote Desktop, SSH or a VNC server. You connect with that server's own program, not with the page.
On the remote computer, `adhoc-remotedesk` only joins whoever comes through the relay to that server, and passes the bytes
unchanged. The page, the token and the AdHoc RemoteDesk key take no part: that server itself checks who comes.

After the remote user presses **3**, the program asks what the relay leads to:

```text
 🤝 Use AdHoc Relay as the way to:
    1  🖥️  AdHoc RemoteDesk           the page of AdHoc RemoteDesk, as on the other ways
    2  🪟  Windows Remote Desktop     Remote Desktop Connection ( mstsc ): a long, strong password on the account is a must
    3  🔌  Another port               of this computer or of its network: you type which
```

| Press | It leads to | You connect with |
|:--|:--|:--|
| **1** | AdHoc RemoteDesk | The page, as above |
| **2** | Windows Remote Desktop, at the remote computer's port 3389 | **Remote Desktop Connection** (`mstsc`) on your computer.<br>As **Computer**, type the line that the program shows, `router.example.org:41933` |
| **3** | The port that the remote user types:<br>`22` on the remote computer, or `192.168.1.5:5900` in its network | That server's program:<br>`ssh -p 41933 router.example.org`, or a VNC viewer at `router.example.org:41933` |

From a console or a script, add `--forward`:

```text
adhoc-remotedesk --relay 'Tr7kQ2xZp4Lm9sWd👉router.example.org:40000👉' --forward 3389
```

The program then shows the line without a token, `router.example.org:41933`, and waits, as on way ③. After each connection, it
waits again at the same port, for the next connection or for the same one after a break.

The program joins at most 64 connections to that server at one time. It closes a connection that comes when 64 are joined already,
and a connection in which no byte goes either way in the first 60 seconds.

With `adhoc-remotedesk`, the data of these servers always passes the relay. The scripts of AdHoc Relay meet directly when the
two can: [AdHoc Relay Server](https://github.com/AdHoc-Protocol/AdHocRelay#any-port-of-the-server) on the remote computer,
and [AdHoc Relay Client](https://github.com/AdHoc-Protocol/AdHocRelay#adhoc-relay-client) on yours, with the same token.

✅ For **2**, Remote Desktop must be on: Windows Pro or above, **Settings > System > Remote Desktop**. Windows Home has no Remote
Desktop: use **1**. When nothing answers at port 3389, the program says so at its start.

✅ The account you log in with must have a password, because Remote Desktop lets in no account without one. Make it long: see
the warning below.

✅ The remote computer stays on and awake while you may connect. A sleeping computer lets nobody in.

> [!WARNING]
> Give the Windows account a long password before you use **2**. The port of meeting is open all the time the program waits,
> and Remote Desktop Connection cannot knock. So whoever dials that port reaches the Windows login, as with port 3389 forwarded
> on a router. Expect guessing. Programs on the internet try every port of every address. When a port answers as Remote
> Desktop, these programs try names and passwords, thousands of them, day and night. The password is all that stops them:
>
> - Use a long password of its own for the account: 16 characters or more, or four or five random words. Use it nowhere else.
> - Do not log in with an account named Administrator, admin or user. Those names are guessed first.
> - Keep the line private, and stop the program when nobody needs it.

AdHoc Relay also blocks an address with more than 5 short connections (refused passwords) at that port
([Guard against guessing](https://github.com/AdHoc-Protocol/AdHocRelay#guard-against-guessing)). But the password stays the first defense.

<a id="way-4"></a>

### 4️⃣ Direct

Use this way when both computers are behind NAT and you have no relay. The page and the program connect directly, with nobody
between them. You install nothing, forward no port and rent nothing.

**On the remote computer**, start the program and press **4**. From a console or a script, use this command:

```text
adhoc-remotedesk --direct
```

The number of lines you exchange depends on the remote computer's router:

| The remote computer's router | Lines | |
|:--|:--|:--|
| Opens a port to the program when the program asks, and has a public address | One: `address:port/token`, as on way ② | [One line](#way-4-one) |
| Opens no port, or has no public address of its own | Two: `rd1o.…` goes to the remote user, `rd1a.…` comes back | [Two lines](#way-4-two) |

The program finds this by itself a few seconds after it starts, and tells which case it is.

<a id="way-4-one"></a>

#### One line: the router opens a port

The program asks its router to forward port 8765 to the program. This is the port forwarding of way ②, but the program does it,
not a person. Routers accept such requests in three protocols, and the program speaks all of them: UPnP (most home routers speak
it), NAT-PMP and PCP. In the same protocols, the program asks for UDP on the same port number too.

Then the program checks that the router's address is public, with no provider NAT before the router. When the router opened the
port and its address is public, the program shows the way ② line:

```text
 📨 Send this line to whoever connects:
    ╭──────────────────────────────────────────────────╮
    │  203.0.113.7:8765/K7QM2XHP9RTA4WZD8CNE-24NDRCK9  │
    ╰──────────────────────────────────────────────────╯
 📋 It is in your clipboard already: just paste it into a message.

 🔁 If that line does not connect: paste here the line from the page ( rd1o.… ), then Enter
```

1. **The remote user** sends you this line. The program already put it in the clipboard, with the token in it.
2. **You** press **2** on the page, because this is a way ② line, and paste the line there. The page connects.

From here, everything is as on way ②. Do not use **4** for this line: on **4**, the answer field shows only after the page makes
its own line.

The router keeps the port for an hour, and while the program runs, it asks for the port again every half hour:

- When you close the program (with **Ctrl+C** or its window), the program closes the port.
- When the program stops without closing the port, the router drops the port within the hour.
- A router that keeps ports only permanently keeps the port until the router restarts.
- When the router gives another port after it restarts, the program prints the new line.

✅ When Windows asks whether `adhoc-remotedesk` may receive connections, the remote user allows it, for public networks too.

✅ A router that does not answer has UPnP turned off. Its web page (usually `http://192.168.1.1`) has a switch for UPnP, often under
Advanced or NAT. Or use the two lines, which do not need UPnP.

❌ From the same network, the internet line may not connect, because many routers do not pass their own address back inside.
On way ④ the program prints no line for this network, but it waits for way ① too. So in the same network, press **1** on the
page. Then paste the internet line with two changes: the remote computer's address in that network, and port 8765. Keep the part
after `/` as it is, for example `192.168.1.20:8765/K7QM2XHP9RTA4WZD8CNE-24NDRCK9`. [Way ①](#way-1) shows how to find that
address.

When the router opens no port, or its own address is not public (a provider NAT is before it), use the two lines.

<a id="way-4-two"></a>

#### Two lines: the page and the program meet over WebRTC

The page and the program meet over WebRTC, as a video call in a browser does. The browser has WebRTC built in, and the program has
its own. Both ask public, free STUN servers for the address that the internet sees them at. A STUN server tells a computer only
this address. The screen and the input go directly between the page and the program.

You and the remote user exchange two short lines by hand, through any messenger:

- The page's line `rd1o.…` goes from you to the remote user.
- The program's answer `rd1a.…` comes back to you, with the token in it.

1. **The remote user** starts `adhoc-remotedesk` and presses **4**. The program asks its 11 STUN servers and waits for the page's
   line. When the router opened no port, the program shows this:

   ```text
    📥 Paste here the line from the page ( rd1o.… ), then Enter
    💡 On the page: 4, then Make the line - it goes into the clipboard there
   ```

2. **You** press **4** on the page, then **Make the line** on arrow ①. The browser asks the page's four STUN servers for your
   device's address. In the picture, each server gets ✓, or goes pale with ✕.
3. **You** send the page's line `rd1o.…` to the remote user, by chat or mail. The page already put the line in the clipboard. If
   the browser does not let the page into the clipboard, press **Put it in the clipboard**.

   The page then shows which STUN servers answered, your line on its way to the remote user, and the wait for the answer:

   ![Way 4 on the page: the STUN servers answered, the page sent its line, and the page waits for the answer](docs/page-4-waiting.svg)

4. **The remote user** pastes your line into the program's window and presses **Enter**. The program asks the STUN servers that
   answered when it started. Then it prints its answer `rd1a.…` with the token in it, and puts the answer in the clipboard.

   From then on, the program sends a short packet to the page's addresses every second. As a result, the remote computer's NAT
   opens for these addresses and lets the page in.
5. **The remote user** sends the answer back to you from the clipboard, in a private message. Do this within 15 minutes, because
   the program waits for the page that long.
6. **You** paste the answer on arrow ②, on the same page. The page connects and waits a minute for the meeting. A reloaded page
   forgets which line the answer goes with.
7. **The page and the program** meet. Then the page checks the key, sends the token, and shows the screen (see
   [When you connect](#when-you-connect)).

   To meet, ICE tries the addresses from both lines, pair by pair, and finds a way through both NATs. DTLS encrypts this way, and
   a data channel opens.

The program's window shows the answer, and then the meeting:

```text
 ✅ The answer is ready
 📨 Send this line to whoever connects:
    ╭───────────────────╮
    │  rd1a.ERBmeVBk…   │
    ╰───────────────────╯
 📋 It is in your clipboard already: just paste it into a message.

 🤝 Met the page: straight, through both routers
```

On the page, the connection is alive. The page and the program met directly, through both routers, and the remote computer let
you in:

![Way 4 on the page: the page and the program met directly through both routers, and the connection is alive](docs/page-4-alive.svg)

Each pair of lines serves one connection. A second viewer, or the same viewer after the connection breaks, makes a new line on the
page and sends it. The program reads lines in its window while it runs, and each line gets its own answer and its own meeting.

A short loss of the network does not end the session, for example a change from Wi-Fi to mobile data. The program waits up to
20 seconds for the page, and the page waits 15 seconds for the program. When the program hears the page again, from its new
address, the session goes on. The data channel is set for long links: it keeps more data in flight before the page
acknowledges it.

The two lines work in one network too, because the answer carries the remote computer's address in that network. But way ① is
simpler there. With `--direct`, the program also waits at `--listen` for ways ① and ② the whole time. It prints their lines when
its router opened a port.

✅ The remote user sends the answer in a private message, because the answer carries the token.

❌ A phone in a mobile network cannot directly meet a router that lets in only what it asked for. The phone's network gives the
phone a new port for each address. The router drops packets from a port that it did not write to.

❌ Two symmetric NATs cannot meet directly either.

The page and the program know about both sides before they try to meet:

- The page tells about its network when it makes its line.
- The program tells about its router when it starts. STUN servers that answer from another of their addresses show this.
- After you paste the answer, the page says at once that the page and the program will not meet.

In these cases, use way ③.

<details>
<summary>What the two lines carry</summary>

| Line | Made by | What is in it | Length |
|:--|:--|:--|:--|
| `rd1o.…` | The page, when you press **Make the line** | The addresses that the STUN servers saw your device at<br>The page's name and password for this meeting<br>The fingerprint of the page's certificate | About 110 characters |
| `rd1a.…` | The program, when the remote user pastes the page's line | The same for the program<br>The program's address in its own network, and its public IPv6 address when it has one<br>The token | About 160 characters |

Each address adds about 10 characters.

The page's line does not carry your device's address in its own network, because the browser hides this address. Each line holds
up to a few addresses. The STUN servers can see a computer at several addresses when its traffic goes out by several ways (for
example, a VPN for some sites). The page and the program try each address.

</details>

<details>
<summary>The STUN servers</summary>

Not every STUN server is reached from everywhere. Google is closed in mainland China, and a server in China may be slow abroad or
not available. For this reason, the page and the program each ask several servers, and continue with the ones that answer:

| Where | The program asks | The page asks |
|:--|:--|:--|
| All over the world | Google, Cloudflare, Twilio, Nextcloud, sipgate | Google, Cloudflare |
| Mainland China | Xiaomi, Bilibili, Mango TV, Douyu, Tencent | Xiaomi |
| Hong Kong | Amazon (region ap-east-1) | Amazon (region ap-east-1) |

- The program asks all of its 11 servers when it starts, and keeps the ones that answer, the nearest first. At each meeting, it
  asks only these servers again. The address that the internet sees depends on the socket, and each meeting has its own socket.
- The page asks its four servers at the same time each time you press **Make the line**, and waits for them 4 seconds at most.
  The page has fewer servers because from five servers on, a browser slows down its search.

</details>

<a id="way-4-datagrams"></a>

#### The datagram channel: pointer and sound

When the session uses the Direct way, the page and the program open a second data channel. This channel carries datagrams. A
datagram is one packet that the network does not send again when it is lost. The channel uses the same connection as the session,
so it opens no port.

**Where it works**

- It works on way ④, and on way ③ after the session moves to the direct way.
- It does not work through the relay, or on way ① and way ②. There, all data goes on the stream.
- The browser of the page must support WebRTC data channels. The page and the program must be of the same release.

**What goes on it.** The channel carries only data that a later value replaces:

- the position of your pointer, from the page to the remote computer,
- the position of the remote computer's pointer, from the remote computer to the page,
- the sound of the remote computer, from the remote computer to the page,
- your microphone, from the page to the remote computer.

Everything else stays on the stream: the mouse buttons and wheel, the keys, the text, the touch input, the video, the clipboard
and the files. The video quality does not change. The file activity log does not change.

**How it helps.** On a link that loses packets, a lost packet delays all the data behind it on the stream. On the datagram
channel, a lost packet delays nothing. The pointer and the sound stay current. When a packet of sound is lost, the page and the
program make up the sound of that packet, so the sound does not click. On a link that loses no packets, the channel changes almost
nothing.

**Safety**

- The channel is inside the same encrypted connection as the stream. Before the channel opens, the Direct way checks the key of
  each side.
- The program accepts datagrams only from the viewer that logged in with the token.
- The program accepts the pointer and the microphone only from the viewer that controls the computer. `--deny input` and
  `--deny microphone` apply to datagrams as they apply to the stream.
- The program limits the number and the size of the datagrams of a viewer. It drops the datagrams over the limit, and the stream
  is not affected.
- The program drops a datagram that is not valid, and the session goes on.

**When the channel is not open.** The session always works on the stream, and the channel is an addition. When the channel is not
open, closes, or the other side does not support it, the pointer and the sound go on the stream. You see no error.

**What you see.** The statistics line of the screen on the page ends with `pointer and sound: datagrams` or
`pointer and sound: stream`. The line shows this only when the session uses the Direct way. The program's window shows a line when
the channel opens and a line when it closes:

```text
 📡 The pointer and the sound go as datagrams now, past the stream: a lost packet no longer holds them back
 📡 The datagram channel is closed ( 1200 sent, 1196 received, 4 dropped ): the pointer and the sound go on the stream again
```

**Settings and cost.** No setting is necessary, and the channel needs no port. The channel starts by itself. When the pointer does
not move and no sound plays, the channel uses no CPU and no network, and it has no timer. For the pointer and the sound together,
it uses less than 30 KB each second, and none of the bandwidth of the stream.

## When you connect

The same steps happen on every way. The picture shows them in order: the connection becomes encrypted, the remote computer proves
its key, the page sends the token, and the screen comes:

![When you connect: the connection becomes encrypted, the remote computer proves its key, the page sends the token, and the screen comes](docs/connect.svg)

The line carries a check of the remote computer's key. The check is the 8 characters after the token and `-`, and these
characters are the first 40 bits of the key's SHA-256.

In the handshake, the remote computer proves its key, and the page compares this key with the check before it sends the token.
If another computer answers at that address, its key does not fit, and it gets no token. The page then says
`Not the computer of the line`, and the picture shows this at the remote computer.

You compare nothing by hand. The line is the proof, because the remote user sent it to you.

If you type a line without the check by hand, the page keeps the key that it saw first at that address. Later, the page refuses
another key at that address. If the remote computer got a new key on purpose (a new `host.key`), press
**Forget the key of this machine** once. A line with the check needs no such step, because the line tells the new key.

<a id="your-computers"></a>

## Your computers

The page keeps the computers that you connected to, each under a name that you give it, such as **Mom's laptop** or **Office**.
The list is at the top of the page, above the four ways. Press a name to connect: the page uses that computer's own way and line.

| What | How |
|:--|:--|
| Add a computer | Press **📷 Scan** on the line field, and point the phone at the QR code in the program's window.<br>The page asks **Which computer is it?**. Type a new name, or press a name that you have.<br>When the line has an address that is in the list already, the page offers the name of that address |
| Give it its new line | The line changes after a [new token](#new-token), and at each start on way ③ with a dynamic port.<br>Press **📷 Update** on the computer and read the QR code again: the same name gets the new line.<br>Or scan with **📷 Scan** and press the computer's name |
| See its line | **Line** shows the line under the name, and hides it again |
| Take it to your computer | Press **Copy**, or **Send** on a phone (to a messenger or to mail).<br>On your computer, paste the line into the page there |
| Wake it | **⏰ Wake**: another computer of its network, connected and controlled from this page now, sends it the signal of Wake-on-LAN.<br>The button shows for a computer that told its network card when you connected to it |
| Give it another name | ✎ |
| Forget it | ✕ |

✅ To wake a computer, turn on Wake-on-LAN for its network card in two places. One is its BIOS or UEFI. The other is the
card's driver in Windows: **Power Management**, **Allow this device to wake the computer**. A computer on a cable wakes more
surely than one on Wi-Fi.

The page also keeps a line that you paste by hand, after the remote computer lets you in. The page keeps it under the name that
the remote computer tells, and ✎ gives it your name. The way ④ answer `rd1a.…` is for one meeting only. When you scan the answer,
it goes into its field and connects, but the page does not keep it.

The page keeps 20 computers, the last used first, in the browser where you open the page. Another browser or another device has
its own list.

**📷 Scan** shows the camera on the page when the browser allows it:

- A page opened from a phone's Downloads gets no camera. Then **📷 Scan** opens the phone's camera app. You take a photo of the
  code, and the page reads the code on the photo.
- On a computer without a camera, **📷 Scan** asks for a picture, such as a screenshot of the program's window.

The browser's own code reader reads the code when the browser has one (Chrome on Android). If not, the page reads the code itself.

### The language of the page

The page speaks ten languages: English, Simplified Chinese (简体中文), Traditional Chinese (繁體中文), Japanese (日本語), Korean (한국어),
German (Deutsch), French (Français), Spanish (Español), Portuguese (Português) and Italian (Italiano). It takes the language of your
browser. When the browser language is not one of these, the page speaks English. The same ten languages are used for this
guide: see the
list of languages at the top.

To change the language, use the list at the top right of the page. In a session, press ⋯ in the bar: the list is
at the bottom of the ⋯ menu. The page keeps your choice in the browser. The start page changes at once. A computer that is already open
changes language when you connect to it again.

The page does not translate what comes from the remote computer: the names of files and folders, the name of the computer, and the
messages of the browser. The picture of the program's console on the diagram stays in English.

### The language of the program

The program and the Android app speak the same ten languages as the page. The program takes the language of the system. The app takes
the language of the phone, or the language that you choose for the app in the settings of Android. When the language of the system is
not one of the ten, the program speaks English.

To change the language of the program, press **6** at the first question and choose a language from the list. The program keeps your
choice in `adhoc-remotedesk.settings`. From a console or a script, use `--lang <code>` (see [Program options](#program-options)).
The lines of the [file activity](#file-activity) stay in English in every language, because other programs can read them.

## In a session

During a session, the page's bar lies over the top of the remote computer's screen. To hide the bar and get the whole screen,
pull the bar up by its handle, or press the handle. The handle is the short tab with three lines under the bar. Pull or press the
handle again to bring the bar back. The page remembers where you left the bar.

On the left of the bar, you see:

- a dot: green when you control, blue when you watch, yellow when the page connects again
- a small dot for the video link: green (**Video link: good**), amber (**Video link: slow**) or red (**Video link: weak**).
  Hold the mouse over it to read the words
- the computer's name
- the way of the session: **Direct**, or **Through the relay** on way ③ until the page and the program meet directly
- who watches and who controls
- **Take control**, when you only watch

On the right are the buttons, each with an icon. Hold the mouse over a button to see a hint with what the button does:

| Button | What it does |
|:--|:--|
| ◁ ○ □ | A phone only: the phone's Back, Home and Recent apps buttons |
| ⌨ | A device with a touch screen only: shows or hides the on-screen keyboard.<br>A touch on the screen does not bring the keyboard up |
| ✏️ | Your mouse or finger draws over the remote computer's screen and does not control it (see [Drawing over the screen](#drawing-over-the-screen)).<br>While drawing is on, ➚ draws arrows, and the round button changes the color |
| 🔊 | Turns the remote computer's sound on or off on your device.<br>Off when you connect |
| 🎤 | Plays your microphone through the remote computer's speakers.<br>Off when you connect |
| ⬆ | Sends files from your device to the remote computer's Downloads folder.<br>You can also drop files and folders on the screen (see [Files by drag and drop](#files-by-drag-and-drop)) |
| ⬇ | The remote user picks a file, and the page saves it on your device.<br>With a receive folder (see below) the page writes it there |
| 📁 | Opens the file panel: the disks and folders of the remote computer (see [The file panel](#the-file-panel)).<br>Only the viewer who controls sees it, and only when the remote user turns on **Browse** |
| **Whole / 1:1 / %** | How the remote screen fits your window: the whole screen, 1:1, or your zoom in percent.<br>See the list under this table |
| ⛶ | Full screen.<br>**Alt+Tab**, the Windows key and other system keys go to the remote computer too |
| ⋯ | The button with three dots. It opens the menu of settings that you change only sometimes (see below) |
| Red plug | Disconnects |

The **Whole / 1:1 / %** button and the view:

- **Whole**: the remote computer's screen fits your window.
- **1:1**: one pixel of the remote screen is one pixel of your screen, and text is as large as on the remote computer. Use this
  view to see a large screen from a small one. Move the pointer or a finger to an edge of the window, and the view moves that way.
- **%**: your zoom. Move two fingers apart or together to zoom the view about the point between them, as in AnyDesk. The button
  then shows the zoom in percent.
- Two fingers that move together move a zoomed view or a 1:1 view. When the whole screen is in view, they scroll on the remote
  computer.
- On a trackpad, a pinch zooms the view as two fingers do.
- Press the button to switch between **Whole** and **1:1**. When you press it after a zoom, you see the whole screen again.
- When the pixel density of your window changes (the zoom of the browser, or the window goes to another screen), the 1:1 view
  and **Fit** follow it.
- The page keeps Whole and 1:1 for the next time.

The ⋯ menu:

| Item | What it does |
|:--|:--|
| The numbers at the top | The frame size, frames a second, the network speed, and how long the capture, the encoding and the decoding take |
| The list of displays | Shows another display of the remote computer.<br>The display that the remote user works on is marked |
| **Fit** | The remote computer's resolution follows the size of your window.<br>When you turn it off or leave, the resolution goes back to what it was |
| **Auto · 60 fps** | Sets the most frames a second that the remote computer sends.<br>Each press changes it: **30 fps**, then **60 fps**, then **Auto** again.<br>**Auto** follows the refresh rate of your screen, up to 120.<br>More frames are smoother, but they take more of the network and of the remote computer.<br>The page remembers the choice |
| **Data: auto** | Sets the most that the video may take of your network.<br>Each press changes it: **Data: up to 8 Mbit/s**, then 4, 2 and 1 Mbit/s, then **Data: auto** again.<br>In **auto**, the program follows the speed of your network by itself.<br>The page remembers the choice |
| **Grab selection** | Takes the files that are selected in a file manager on the remote computer, such as Explorer. Select them there first.<br>The point is where your pointer was last over the screen. The files come as the files that the remote user copied: see **Save here** below.<br>When nothing is selected there, the bar says **Nothing is selected on the remote computer**.<br>Only the viewer who controls sees this item |
| **Catch files** | Lets the remote user send files to you by drag and drop. A small box shows at the bottom right of the remote computer's screen. The remote user drags files from a window there onto the box, and they come to your device. The box stays for more drops until you press the item again: it then says **Stop catching**.<br>The box works when the program runs in the session of the user who sits there. Only the viewer who controls sees this item, and only when the remote user lets files and the clipboard go |
| **Receive folder: none** | Chooses a folder of your device for the files that the remote computer sends. The item then shows the name of the folder after **Receive folder:** (see [Files by drag and drop](#files-by-drag-and-drop)).<br>**Do not use the receive folder** forgets the folder. Chrome and Edge on a computer only |
| **Swap Ctrl and Cmd** | On a Mac only. Cmd sends Ctrl to the remote computer, and Ctrl sends the Windows key. Use it with a Windows or Linux remote computer, so that Cmd+C copies there.<br>The page remembers the choice |
| **Lock pointer** | Your mouse moves the remote computer's pointer without limits, for games and 3D.<br>**Esc** frees the pointer |
| **Ask for admin rights** | On Windows, the remote user is asked to confirm.<br>Then you can also work in programs that run as administrator |
| **Ctrl+Alt+Del** | Sends Ctrl+Alt+Del: the keyboard of your device cannot, because its own system takes it.<br>On Windows it works when the program runs as a service ([Start with Windows](#start-with-windows)) |
| **Privacy: off / on** | Windows: the remote computer's screen goes black for whoever sits there, and its own mouse and keyboard do nothing. You still see and control it.<br>It goes off when you leave or another viewer takes the control |
| **Restart the machine** | The remote computer restarts after you confirm. Unsaved work in its programs is lost.<br>When the program runs as a service, the page waits up to 10 minutes and connects again |

The menu offers only what the remote user lets the viewers do ([Settings of the program](#settings-of-the-program)).

**The codec.** The remote computer sends H.265 video when its graphics hardware encodes H.265 and your browser decodes it.
Otherwise it sends H.264. You do not choose: the program and the page agree by themselves. When several viewers watch one
display, all of them get the codec that every one of them decodes.

On a narrow screen, such as a phone's, the bar has no room for the file buttons and the full screen button. These buttons are in
the ⋯ menu too, and the computer's name is in the dot's hint.

Also:

- **Keyboard.** The remote computer's keyboard layout applies, as if your keyboard were plugged into the remote computer.
- **Clipboard.** Copied text and pictures go both ways. A picture goes as PNG, up to 16 MB. Copy a picture on your device and press
  **Ctrl+V** on the page. The picture goes to the remote computer's clipboard and is pasted where the focus is there. The browser
  asks once for permission to read the clipboard.
- **Files by the clipboard, to the remote computer.** Copy files or folders in the file manager of your device, and press
  **Ctrl+V** on the page. They go to the remote computer's clipboard. Then the paste puts them where the focus is there, such as
  a folder in Explorer or a message in a messenger.
- **Files by the clipboard, from the remote computer.** When the remote user copies files there, the bar says how many, and
  shows **Save here**. With a receive folder, the files go there at once. Without one, press **Save here** and choose a folder:
  the files go there, with their folders. A browser that cannot write to a folder downloads them one by one instead. A name that
  is in use gets a number, as in the receive folder: a saved file never replaces another.
- **Touch.** Up to ten fingers on Windows and on Linux with Wayland.
- **Reconnection.** When the connection breaks, the page tries again 10 times. The first try comes after 0.4 seconds, and the
  next ones come 2, 4, 8, 16 and then 30 seconds apart. When the network comes back, the page tries at once. While the tab is
  hidden, the page does not try: it tries when you show the tab. After a restart that you asked, it tries every 10 seconds for
  10 minutes.
- **Hidden tab.** While the page is in a background tab or a minimized window, the remote computer sends no video and spends
  nothing on it. The picture comes back when you return.
- **Slow network.** The picture gets coarser instead of lagging. The remote computer lowers the quality when the network falls
  behind, and raises it again when the network keeps up. When a viewer that is alone stops acknowledging the pictures for a
  while, the program drops the pictures that wait and sends a new whole picture.
- **Weak network.** When the video link stays weak for a few seconds, the bar says `The network looks weak: the picture may
  lag.` once in a session. A button beside it, such as **Limit data to 4 Mbit/s**, sets the data limit one step lower (see
  **Data** in the ⋯ menu).
- **A frozen picture.** The page watches the video decoder of your browser. When the decoder freezes or fails, the page makes a
  new one. When it fails again and again, the page connects again and tells you in the bar. When H.265 fails, the page connects
  again and asks for H.264 only, and tells you in the bar. It keeps this choice for that computer until you close the tab.
- **Screen awake.** While a session is live and you see the page, the screen of your device stays awake. The page asks the
  browser for this, whatever the battery setting of the phone is.
- **Mac keyboard.** A key that you press with **Cmd** is released with **Cmd**, so no key stays down on the remote computer.

<a id="files-by-drag-and-drop"></a>

### Files by drag and drop

**To the remote computer.** Drag files and folders from your file manager and drop them on the screen. A folder goes with all
its files and its folders, up to 100 000 files in one drop. The first file of a drop has any size. A next file goes only while the
files of the drop are 1 TiB or less together. When a folder has no files, nothing of it goes. Only the viewer who controls can
drop files, and only when the remote user lets files go.

- **The pointer follows your hand.** While you drag, the remote computer's pointer moves with yours. Near your pointer a label
  says where the files go:
  - **Copy to** and a name: the folder of the Explorer window, or the desktop, under the pointer.
  - **Copy to Downloads**: the remote computer's Downloads folder.
  - **Copy to Downloads** and a program name in brackets, then **takes no drop**: a program is under the pointer, and the
    files go to Downloads.
  - No label: nothing can be dropped there.
- **Where the files land.** On Windows, the files go to the folder under the pointer when you drop them. In all other cases they
  go to the Downloads folder. A file never replaces another file: the new one gets a name such as `report (2).txt`.

**From the remote computer.** The page saves what the remote computer sends in one of two ways:

- **With a receive folder.** In the ⋯ menu, press **Receive folder: none** and choose a folder of your device, once. The page
  keeps the folder, and the menu item shows its name. The page then writes each file into the folder piece by piece, and keeps no
  copy of it in memory, so a large file is no problem. A folder of the remote computer keeps its folders. A name that is in use
  gets a number: `report (2).txt`. A transfer that fails or that you cancel leaves no part of the file.
  When you connect again, the browser can ask you to allow the writing in the folder. The item then says **( press to allow )**.
  The page asks at your first press or key in the page, or press the item.
- **Without a receive folder.** The page gathers the file in memory and the browser downloads it. **Save here** asks for a folder
  each time.

The page saves a file of the remote computer only when you asked for files: with a button, in the file panel, with a paste, or
with **Catch files** on. A file that comes without a request is dropped. A file that has more bytes than the remote computer said
fails, and the other files go on.

The page cleans each name that the remote computer sends before it saves the file, with a receive folder or without: it removes
`\`, `:`, control characters, the characters that turn text around and the characters that have no width, shortens a name to 240
characters, and refuses `.` and `..` in a path and a path deeper than 32 folders.

**Groups of files.** The files of one drop, one paste or one folder go as a group. They go one after another, and the page does
not wait for the answer to each file. Up to 64 files and 64 MiB wait for an answer at one time. The remote computer answers in
the order of the files. A file that fails fails only itself, and the other files go on.

While a group goes, the line in the bar says **File 3 of 12** with the name and the percent. It also shows the size of the
group and the number of failed files. After 2 seconds, it shows the speed and the time left too. When nothing moves for 10
seconds, the line says so. At the end, the line says, for example, **Saved 11 files, failed 1:** and gives the name and the
reason of the first failed files (three at most). **Cancel** in the bar stops the group and removes the half file.

A transfer cannot start while another goes. The page refuses a drop then, and the bar says **Wait: a file is on its way.** A
folder that the remote computer sends comes as a group too. The group ends when the program says that it sent the last file.

<a id="the-file-panel"></a>

### The file panel

The file panel is a drawer on the left of the page. It shows the disks and folders of the remote computer as a file manager does.
You open a folder there, and the files that you drop go into exactly that folder. Nothing is guessed from what is under the
pointer on the screen.

The 📁 button, or **Files** in the ⋯ menu, opens the panel. The button shows only when the remote user turned on **Browse**
(see [Settings of the program](#settings-of-the-program)), when files are allowed, and when you control the computer. Press the
**×** button or **Esc** to close the panel. The panel stays open or closed until the session ends. On a narrow page the panel
takes the whole width.
While the panel has the focus, your keys go to the panel and not to the remote computer. Press the screen to send keys to the
computer again.

- **The first level.** The panel shows the shortcuts (Desktop, Downloads, Documents, Pictures) and the disks. A disk shows its
  label, and a bar with its free and total space.
- **Moving.** Press a name once to select it, and press it twice, or press **Enter**, to open a folder. **Backspace** or the ↑
  button goes up a folder, and ← goes back. The path above the list is a row of names: press one to jump there. Press the
  empty part of the path, or **Ctrl+L**, to type a path.
  The arrow keys, **Home**, **End** and **Page Up** and **Page Down** move the selection. A letter jumps to the next name
  that begins with it. **Ctrl** and **Shift** select more than one name; **Ctrl+A** selects all. ⟳ or **F5** reads the folder again.
- **Long folders.** The panel asks for 500 names at a time and asks for the next part when you scroll to the end.
- **Two views.** The switch at the top right of the panel chooses the view. **Compact** shows an icon and a name, in columns
  that go from top to bottom and then to the right, as the List view of File Explorer does. **Table** shows the name, the
  size and the date. The page remembers your choice.
- **Hidden files.** Hidden files show only when **Hidden files** is on. It is off at first.
- **Links.** A link, a junction or another reparse point shows with its own icon. The panel never opens it, and the remote
  computer never follows it.
- **New folder.** **New folder** asks for a name and makes the folder in the open folder. A name has one part: it has no `/` or `\`.
- **Upload.** Drop files and folders on a folder in the list: the files go into that folder. Drop them on the empty part of
  the list: they go into the
  open folder. The folder under your hand has a frame, and a label says **Copy to** and its name. **Upload files** and
  **Upload folder** send into the open folder. A folder goes with all its files and its folders, as on the screen. The first level has
  no open folder: drop on a disk or a shortcut there. The panel shows each file as it goes. When the transfer ends, the list
  is read again.
  When the remote computer cannot take the files into the folder, the panel says so, and no file goes.
- **Download.** Select files and folders, and press **Download**, or press a file twice. The remote computer sends them one after
  another, and the page saves them as it saves the other files of the computer (see [Files by drag and drop](#files-by-drag-and-drop)).
  The first time, the page asks you to choose a receive folder. A folder of the remote computer comes with its folders. You
  cannot start another transfer while files come.
  A disk and a link cannot be downloaded.
  You can also drag the selected names and let them go outside the page, on your desktop or in a folder window. This does the
  same as **Download**.
  The browser can ask for the receive folder only soon after a press. When it does not, the page says to press **Download**.
- **Changes on the remote computer.** This part works only when the remote user turned on **Browse** and **Change** (`--allow modify`).
  Then a second row of buttons shows: **Rename**, **Delete**, **Cut**, **Copy** and **Paste**. They act on the selected names. The
  panel does one change at a time, and reads the folder again after each one. The bar shows the result, such as **Deleted 3 items**,
  or **2 done, 1 failed:** with the name of the first item that failed and the reason. A disk, a link and a name with a replacement
  character cannot be changed.
  - **Rename (F2).** The name becomes a field, with the name without its extension selected. **Enter** accepts and **Esc** cancels.
    The panel checks the new name at once, with the rules of the remote system: no `/` or `\`, no control character, not `.` or `..`,
    255 characters at most. On Windows there are more rules: none of `<>:"|?*`, no dot or space at the end, no device name
    such as `CON`.
    A name that is there already is refused.
  - **Delete (Del).** The panel asks first, with the count and the first names. **Cancel** has the focus. **Move to the
    trash** sends the
    items to the trash of the remote user, who can restore them there. Nothing is deleted for good. When the trash cannot take an item,
    it stays, and the panel says so. A phone has no trash, so the panel says that the files cannot be deleted from the page.
  - **Cut, Copy and Paste (Ctrl+X, Ctrl+C, Ctrl+V).** The names are kept in the page, not on the clipboard of your device or of the
    remote computer, and they are forgotten when the session ends. A cut name shows dimmed. **Paste** puts the items into the open
    folder, or into the folder that you selected, when you selected only one folder. A folder cannot go into itself.
  - **Drag.** Drag a name, or the selected names, onto a folder in the list or onto a name of the path to move them there. Hold
    **Ctrl** to copy. The target has a frame, and a label says **Move** or **Copy**. This is not a drop of files from your
    device: that one uploads.
  - **Limits.** The panel sends up to 256 names at once. A name that is in the target folder is never overwritten: that item fails
    with **is already there**. The remote computer never changes some places, such as the root of a disk, the system folders and
    the folder of the program itself. The panel says that such an item is protected.
- **When it fails.** The panel says it in words: no such folder, not allowed by the system of the remote computer, not a folder,
  the path is refused, the remote user did not allow it, the remote computer is busy, or it did not answer in 10 seconds.
  **Try again** asks again.

A name that the remote computer could not take as it is - control characters, or more than 255 characters - shows with a
replacement character and a line through it. The panel does nothing with it.

### Drawing over the screen

To show the remote user where to tap or which field to fill, draw on the remote screen instead of explaining. Press **✏️** in the
bar. While drawing is on, your mouse or finger draws, and the remote computer gets no input.

| You | The remote user sees |
| --- | --- |
| Draw a line | The line, over every window, while you draw it |
| Tap or click | A rippling ring at that point, which says "here" |
| **➚ Arrow** on, then draw | An arrow from where you began to where you let go |
| **●** | Changes the color: red, yellow, green, blue |

Each mark stays for a moment and fades by itself in about 2.5 seconds. The marks let the mouse and the touches through, so the
remote user continues to work under them. You see the marks in the picture as the remote user sees them. Every viewer can draw,
not only the viewer who controls.

To give the remote user a value to type, use the clipboard. Copy the value on your device and press **Ctrl+V** on the page. Then
the remote user pastes the value into the field that the mark shows.

| Remote computer | The marks |
| --- | --- |
| Windows, macOS | Shown over everything |
| Linux with X11 | Shown when a compositor runs (GNOME, KDE and most desktops have one) |
| Linux with Wayland | Not shown: Wayland lets no program put a window over the others |
| Android | Shown over the other apps after the remote user allows **Display over other apps**.<br>The app has a button for this |

### Several viewers

Up to 8 devices that have the token can be connected at the same time, and each device shows the display that it chose. All the
viewers see the screen, and one viewer controls:

![Several viewers: all of them see the remote screen, and one of them controls](docs/viewers.svg)

The bar shows how many viewers watch and who controls. A viewer who comes in controls at once, and the others watch. A viewer who
watches takes the control back with **Take control**. The keyboard, the mouse, **Fit**, the microphone, the clipboard and the
files reach the remote computer only from the viewer who controls. The remote computer prints who comes in and who leaves.

### Several computers at once

One page can connect to several remote computers at the same time, each in its own tab, and you lay them out as you like:

| What you do | What happens |
| --- | --- |
| **+** at the right of the tabs | The form comes back. Paste the line of another computer, and the computer opens in its own tab beside the others.<br>**← Back to the computers connected** returns without connecting |
| Drag a tab to an edge of another computer | The screen splits: the two computers side by side, or one above the other.<br>Drag more tabs, and they tile the page as a mosaic. You can move the borders between them |
| Drag a tab onto the tabs of another group | The tab joins that group |
| **▣** | The group floats over the others, anywhere on the page, at any size.<br>Press **▣** again to put the group back among the others |
| **⧉** | The computer opens in its own browser window. Put the window on another monitor, or beside other programs.<br>When you close the window, the computer comes back as a tab.<br>If the browser blocks the window, the browser says so: allow pop-ups for the page |
| ✕ on a tab | Disconnects that computer |

A tab shows its computer's name, with ⟳ while the connection is lost and the page connects again.

Only the computers that you see send their screens. A computer behind another computer's tab, or under the form, does not
capture or encode its screen, and its connection carries no video. The computer stays connected and shows its screen at once
when you press its tab.

## Android

### A phone as the remote computer

The app `AdHocRemoteDesk.apk` from the release is for a phone or a tablet with Android 10 or later. It shows the phone's screen on
the same page that you use for a computer.

1. **On the phone**, install `AdHocRemoteDesk.apk`. Android asks once to allow apps from this source.
2. **On the phone**, open AdHoc RemoteDesk and pick one of the four ways, as on a computer.
3. **On the phone**, press **Show this screen**.
4. **On the phone**, Android asks whether to show the screen. Pick **the entire screen** (not a single app), then press **Start**.
   AdHoc RemoteDesk asks Android for the whole screen.
5. **On the phone**, send the line to the person who connects. The app puts the line in the phone's clipboard at once, marked as
   sensitive: Android 13 and later do not show it in the preview of the clipboard. When nothing else is copied, the app removes the
   line from the clipboard after 60 seconds. **Share** under the line sends it to a messenger.

On way ③ the phone is ready for you at once. On way ④ it waits for the page's answer: paste the answer into the app.
**Details** opens what the app says about each step.

While the phone shows its screen, a notification says so. **Stop** in the notification or in the app stops the showing.

The app keeps its token, as the program does, so the token in the line does not change from one start to the next. To lock out
the lines that you gave, press **🔑 New token: the lines given before let nobody in** under **Show this screen**. The app
shows the new line at the next start.

What the phone does in this version:

| What | How |
| --- | --- |
| The screen | The phone's hardware encodes it, at the size that the encoder accepts.<br>When the phone turns, the picture on the page turns too |
| The sound | The sound that apps play, if they let Android capture it: music, video, games.<br>Calls, never.<br>For the sound, Android asks for the microphone permission |
| Your fingers and mouse | Taps, swipes, drags, a long press, two fingers. The phone gets them as you make them, not after.<br>The left mouse button is a finger, the right button is **Back**, the middle button is **Home**.<br>The wheel scrolls |
| The phone's buttons | **◁ ○ □** in the page's bar: Back, Home, Recent apps.<br>**Esc** is Back too |
| Your keyboard | What you type goes into the field in focus on the phone, in any language, because the page sends characters, not keys.<br>From Android 13, Enter, Backspace, Delete, the arrows, Home and End work in the field.<br>Before Android 13, only Enter, Backspace and Delete work (Enter from Android 11) |
| Your microphone | Press **Microphone** on the page, and the phone plays your voice on its speaker.<br>The app keeps its own sound out of the sound it sends, so your voice does not come back to you |
| Text and pictures from the computer | **Ctrl+V** on the page pastes them into the field in focus on the phone. A picture goes in if the app on the phone accepts pictures (a messenger does).<br>If the phone does not let you control it, they are in the phone's clipboard. Tap a field, hold, then tap **Paste** |
| Text and pictures to the computer | **Ctrl+C** or **Ctrl+X** on the page copies on the phone, and the copy goes to the computer's clipboard at once.<br>The remote user can send them too:<br>• text selected in any app: **To the computer** in the selection menu<br>• text or a picture shared to AdHoc RemoteDesk, from the gallery too<br>• anything copied: **Send the clipboard** in the notification<br>Then paste them on the computer |
| Files from the computer | They go into the app's folder: `Android/data/org.unirail.adhoc.remotedesk/files/Download` |
| Files from the phone | Press **Get a file** on the page. The phone shows its file picker, the remote user picks the file, and the page saves it.<br>Only the viewer who controls can ask. The phone shows at most 2 pickers at one time, for all viewers together |

Android lets an app read the clipboard only while the app is in front. For this reason the phone does not send its clipboard by
itself: the text goes only when someone sends it.

For control from the page and for the marks, the remote user must allow two permissions once (see
[What to allow on the phone](#what-to-allow-on-the-phone)). Until then, the phone only shows its screen, and the page's bar says
**✋ The phone does not let you control it yet**. The message goes away as soon as the remote user turns the control on.

While AdHoc RemoteDesk shows the screen, the phone's screen stays on, because Android stops the showing when the phone locks. If the
phone locks anyway, or someone stops the showing from the system bar, the phone says so in a notification. Then open
AdHoc RemoteDesk and show the screen again.

**Battery saving** is a setting of the app: **Off**, **Auto** or **On**. The default is **Auto**. When saving is on, the phone
sends a smaller picture at 30 frames a second at the most, and a screen that does not change is sent again after 1.5 seconds, not
after 0.25 seconds. The cost is a little more delay when the screen starts to change. **Auto** turns saving on when the battery is at
20% or less, or when Battery Saver is on, and turns it off while the phone charges. **On** keeps saving on also while the phone
charges. Below 10% and not charging, the phone sends 15 frames a second at the most. The app shows the state, and the leaf icon in
the bar of the page shows it to the viewer. When the page is hidden, the phone stops the encoder and the display does not feed it.

### What to allow on the phone

The app needs these permissions:

| What | What for | When |
| --- | --- | --- |
| Showing the screen | The picture.<br>In the Android window, pick **the entire screen** (not a single app), then **Start** | At each start, because Android asks every time |
| Microphone, notifications | The sound that apps play (Android grants it as the microphone permission).<br>The notification that the screen is shown | Once, at the first start |
| Display over other apps | The marks that the viewer draws | Once. In the app, **Allow** beside **Marks over the screen** opens the Android page. Turn AdHoc RemoteDesk on there |
| Accessibility: **AdHoc RemoteDesk: control from the page** | Taps, swipes, the phone's buttons, typing | Once, with the steps below |
| All files access | The folders of the whole storage in the file panel of the page. Only when **Files in the page** is on | Once. In the app, **Allow** beside **All files of the phone** opens the Android page. Turn AdHoc RemoteDesk on there |

The app shows what is not allowed yet under **Finish the setup, once**, and hides this section when everything is allowed. Some
phones, Xiaomi among them, turn the control off when a new version of the app is installed. Then the row shows again: turn the
control on as the first time.

The app has two switches for the file panel of the page. Both are off at first.

| Switch | What the viewer can do when it is on |
| --- | --- |
| **Files in the page** | The viewer that controls the phone sees its folders, takes files from it and puts files in them (the option `--allow browse`). The app then asks for **All files access** |
| **Change files in the page** | The viewer can also rename, move and copy files and folders (the option `--allow modify`). The switch works only when **Files in the page** is on. When you turn **Files in the page** off, this switch turns off too |

The app cannot delete on the phone, because a phone has no trash that a program can use, and the program deletes only to a
trash. When the viewer asks to delete a file, the phone keeps it and the page says that the file could not go to the trash.

Android lets an app control other apps only as an accessibility service. Each phone maker puts the list of these services in a
different place. To turn the control on, the remote user does these steps on the phone:

1. In AdHoc RemoteDesk, press **Turn on** beside **Control from the page**. Android opens **Accessibility**.
2. Scroll **Accessibility** to the end, to the list of services from installed apps. On a Xiaomi phone, this list is
   **Downloaded apps** under **Permissions**:

   ![The Accessibility settings of a Xiaomi phone, with Downloaded apps at the end](docs/android/accessibility.png)

3. Tap **AdHoc RemoteDesk: control from the page**. Turn on **Use AdHoc RemoteDesk: control from the page**, and allow it in
   the window that opens. The switch is then on:

   ![The AdHoc RemoteDesk control service with its switch turned on](docs/android/control-on.png)

   You do not need the shortcut switch below it. That switch only puts an accessibility button on the screen.

4. If the switch is grey and Android says that the setting is restricted, allow restricted settings for the app first. Android
   needs this for an app installed from a file. Open **Settings → Apps → AdHoc RemoteDesk**, tap **⋮** at the top right, tap
   **Allow restricted settings**, and go back to step 1.

If the list of services is not where step 2 says, look for it by the phone maker:

<details>
<summary>Where each phone maker puts the list of services</summary>

| Phone | The list of services in Accessibility |
| --- | --- |
| Xiaomi, Redmi, POCO (HyperOS, MIUI) | Tab **General**, at the end: **Permissions → Downloaded apps** |
| Google Pixel, Motorola, Nokia: Android as Google makes it | **Downloaded apps** (Android 12 and before: **Installed services**) |
| Samsung (One UI) | **Installed apps** |
| OnePlus, OPPO, realme (OxygenOS, ColorOS) | **Downloaded apps** |
| vivo (OriginOS, Funtouch OS) | **Installed services** |
| Honor, Huawei (MagicOS, EMUI) | **Installed services** |

The Xiaomi path is the path of HyperOS on Android 16. The other names are as each system shows them, and a new version of a
system may move them.

</details>

If you still cannot find a setting, use the search in **Settings** (the magnifier at the top) with these words:

| To find | The words to search for |
| --- | --- |
| The service itself | AdHoc RemoteDesk |
| The list of services | Downloaded apps, Installed services, Installed apps |
| The grey switch | Allow restricted settings |
| The marks | Display over other apps |

Or press **How on this phone?** under the row in the app. The phone's browser then searches the web for how to do it, with the
phone maker and the Android version in the search words.

### A phone as your device

The page works in Chrome on a phone or a tablet as it does on a computer. Download `AdHocRemoteDesk.html` from the release to the
phone, open it in Chrome, and paste the remote computer's line. Then your fingers work like this:

| On your phone | On the remote computer |
|:--|:--|
| Tap, drag, a long press | Touch on Windows and on Linux with Wayland.<br>The mouse on macOS and on Linux with X11 |
| Tap, then at once touch and hold at the same place | The right mouse button at that place: the menu of what the tap selected |
| Two fingers moving together | When the view is zoomed or at 1:1, they move the view on your phone.<br>When the whole screen is in view, they scroll on the remote computer |
| Two fingers apart or together | They zoom the view on your phone, not on the remote computer |
| A finger at an edge, when the view is at 1:1 or zoomed | The view moves that way |
| Tap the field, ⌨ in the bar, then type | The phone's keyboard comes up and types text where the remote computer has its cursor. ⌨ again hides the keyboard.<br>The remote screen moves up with the keyboard and keeps its size, so the field you tapped stays above the keyboard.<br>A touch on the screen does not bring the keyboard up |
| ✏️, then a finger | Draws over the remote computer's screen |
| ⌘ in the bar | Shows a row of the keys a phone has not, under the bar: Ctrl, Alt, Shift, Win, Ctrl+Alt+Del, Esc, Tab, Del, the arrows, Home, End, PgUp, PgDn, F1-F12, PrtSc |

The bar fits the narrow screen. The files and the full screen are in its menu ⋯. The bar's handle hides the bar, so the remote
screen fills the whole phone screen.

In the row of keys, Ctrl, Alt, Shift and Win stay down until the next key. Tap **Ctrl**, then **C** on the phone's keyboard, and
the remote computer gets Ctrl+C. Tap a held key again to let it go. The row scrolls sideways for the keys after F1.

<a id="options-of-the-program"></a>
<a id="program-options"></a>

## Program options

When you start the program without options (with a double click), it asks in its window for what it needs. It keeps your answers in
`adhoc-remotedesk.settings` beside it. With options, the program asks nothing, so you can start it from a console, a script or a
service.

| Option | Default | What it does |
|:--|:--|:--|
| `--listen <address:port>` | `0.0.0.0:8765` | Where the program waits for the page on ways ① and ② |
| `--token <token>` | the variable `RDP_TOKEN`, else the token in `adhoc-remotedesk.settings` | The token that the page must give.<br>If `adhoc-remotedesk.settings` has no token, the program makes one and keeps it there |
| `--key <file>` | `host.key` beside the program | The remote computer's key. The page recognizes the computer by this key |
| `--software` | | Windows: the processor encodes the video, even when the graphics card can. The video is then H.264.<br>A screen larger than 4096 pixels on a side is then sent at half its size |
| `--gdi` | | Windows: the program copies the screen with GDI, not with the duplication of DXGI, and the processor encodes the video, as with `--software`. It does that by itself when the duplication does not start (a virtual machine without a graphics card, a remote session, a driver without it).<br>GDI is slower: a screen of 4K or more gives fewer frames a second. The variable `RDP_GDI=1` does the same |
| `--relay <the line of the relay>` | port `40000` | Way ③: the program meets the page through this relay with AdHoc Relay.<br>Give the relay line in quotes, as the AdHoc Relay page on the router copies it.<br>The form of the line is below the table |
| `--relay-password <16 characters>` | the variable `RDP_RELAY_PASSWORD` | The relay password or key, when the `--relay` line has none |
| `--forward <port>` or `--forward <address:port>` | | Only with `--relay`.<br>The relay leads to this port of the remote computer, such as `3389` (Windows Remote Desktop), or to an address:port in its network. It does not lead to AdHoc RemoteDesk.<br>See [The relay for other servers](#relay) |
| `--direct` | | Way ④.<br>First the program asks the router to open the `--listen` port to this computer, for one line.<br>If the router does not open it, the program meets the page over WebRTC, and you paste the page's line into the program's window.<br>All the time, the program also waits at `--listen` for ways ① and ②.<br>You cannot use it together with `--relay` |
| `--deny <what>` | | What the viewers may not do, parted by commas: `input`, `clipboard`, `files`, `sound`, `microphone`, `privacy`, `restart`.<br>For example, `--deny files,restart` |
| `--allow <what>` | | What the viewers may do only when you allow it, parted by commas. The names are `browse` and `modify`.<br>`browse`: a viewer that controls the computer can list its disks and folders, make a folder, take a file or a folder from it, and choose the folder for the files that it sends. It needs `files`, so `--deny files` stops it.<br>`modify`: the viewer can also rename, move, copy and delete (to the trash) what it sees. It needs `browse`.<br>The program does this with the rights of the user at the console.<br>For example, `--allow browse,modify` |
| `--lang <code>` | the language that you chose in the menu, else the language of the system | The language of the texts of the program: `en`, `zh-CN`, `zh-TW`, `ja`, `ko`, `de`, `fr`, `es`, `pt` or `it`.<br>`--lang auto` takes the language of the system, and not the one that you chose in the menu.<br>The menu does the same with **6**, and keeps the choice. The lines of the file activity stay in English |
| `--install`, `--uninstall` | | Windows, as administrator: makes the service that starts the program with Windows, or removes it. The service takes the settings of `adhoc-remotedesk.settings` beside the program. The menu does the same with **5**, then **8** ([Start with Windows](#start-with-windows)) |

The `--relay` line:

- Before the first 👉 is the relay password, or the key of a fixed port or of a user.
- After `:` is the relay's port of requests, when it is not 40000.
- You can leave out the 👉 at the end.
- If the relay's address changes, the line has 🌐 in place of the first 👉, and the program reads the relay's address:
  - Each part between two 🌐 is a read key, 👉, the relay where the program reads the address, `:` and that relay's port.
  - After the last 🌐 is the port of requests of the relay you connect through.
- You can type 👉 as `>` and 🌐 as `@`.

Examples:

```text
adhoc-remotedesk --token MySecretToken2026          a token of your own, not the kept one
adhoc-remotedesk --listen 192.168.1.20:9000         only in the local network, on port 9000
adhoc-remotedesk --relay 'Tr7kQ2xZp4Lm9sWd👉router.example.org:20000👉'                      a relay whose port of requests is 20000
adhoc-remotedesk --relay 'Fx2pL8wNq7Rk3mZa👉router.example.org:40000👉'                      the key of a fixed port of it: the same line at every start
adhoc-remotedesk --relay 'Tr7kQ2xZp4Lm9sWd🌐Rk8mP2qLx3Vb7NtY👉198.51.100.9:40000🌐40000👉'  its address changes: read at 198.51.100.9
```

## Safety

**The token**

- Only someone with the token gets in.
- After 5 wrong tokens in a row from one address, the remote computer lets that address in no more for a minute. A right token
  clears the count of its address. The count of an address starts again after 10 minutes without a wrong token. An IPv6 address
  counts by its first 64 bits (its /64 network), because a computer can use any address of that network.
- Pages that meet the program over WebRTC (way ④ with two lines, and way ③ after the session moves to the direct way) come from the
  program's own address, so they share one count. The limit of connections of one address does not apply to them.
- The remote computer lets nobody in while the wrong tokens of the last minute from all addresses together are 200 or more.
- The program takes at most 64 connections at one time, 16 of them from one address, and 40 new connections from one address in
  10 seconds. It closes a connection that has not logged in after 45 seconds.
- The program makes the token at its first start and keeps it, so the line does not change. `--token` gives another token.
- `adhoc-remotedesk.settings` beside the program keeps the token as plain text. On Linux and macOS, the program makes this file,
  and the key file, for its owner alone. With the service on Windows, only the system and the administrators can read them. In
  other cases, anyone who can read the program's folder can read the token.
- To lock out all the lines given before, press **5**, then **9** ([New token](#new-token)).
- The lines with the token go through the clipboard. A clipboard history (on Windows, **Win+V**) or a clipboard shared between
  devices keeps them. The phone app marks the line as sensitive and removes it after 60 seconds.
- The page keeps [your computers](#your-computers) in its browser, with their lines and tokens. Anyone who uses that browser can
  connect to them while the program there runs with the same token.
- ✕ beside a computer in the list makes the page forget it.

**The key**

- The page checks the remote computer's key.
- If a different key answers at an address that the page knows, the page refuses it, because someone else may answer there.

**Encryption**

- Everything between your device and the remote computer is encrypted with [Noise](https://noiseprotocol.org/).
- The routers on the way and the relay pass the data without reading it.

**The relay**

- `adhoc-remotedesk.settings` beside the program keeps the relay password as plain text, apart from the relay address.
- That file keeps the protection that is told above for the token: anyone who can read it can read that password.
- The relay password or key never travels over the network. The program names the password or key by its id and signs with it.
- The program accepts only the answers that the key signed.
- The relay gives the port of meeting only to the program's id: 8 random bytes, new at each start.
- The relay gives a fixed port only to its key.
- Only the address that the program sent its request from can open the port of meeting.
- Anyone who reaches the port of meeting still needs the token.
- With `--forward`, the relay leads straight to the named server. Anyone who dials the port of meeting reaches that server, with
  no AdHoc RemoteDesk token.
- That server's own login is then its only protection. See [The relay for other servers](#relay).

> [!WARNING]
> Give the server behind `--forward` a login that is hard to guess, because people will try to guess it. For Windows Remote
> Desktop, use a long password of its own, 16 characters or more.

**Way ④**

- With one line, the router opens the program's port to the internet while the program runs, as on way ②.
- Then only someone with the token gets in, and the port closes when the program stops.
- With two lines, the program's answer carries the token, and the answer goes only to the person who sent the line.
- The STUN servers learn the addresses of both sides and nothing more.
- The data goes straight between both sides, encrypted twice: by DTLS, and by Noise inside it.

**The phone**

- The app controls the phone only while it shows its screen, and only for the viewer with the token.
- The app's accessibility service does nothing else.
- The remote user can turn the service off in the phone settings at any time.
- The app puts the line, which holds the token, in the clipboard marked as sensitive, and removes it after 60 seconds when it is
  still there.
- Only the app itself can make the phone send its clipboard to the computer. No other app can.
- The app keeps its own sound out of the sound it sends, so the page's microphone does not come back to the page.

**What the remote user decides**

- The remote user chooses what the viewers may do ([Settings of the program](#settings-of-the-program)). The program refuses what
  is switched off, whatever a page asks.
- Privacy turns off by itself when the viewer that turned it on leaves, or no longer controls.
- The file panel is off until the remote user allows it (`--allow browse`, or **0** in the settings). Then a viewer that controls
  the computer can read and write wherever the user at the console can, and nowhere else. With the service, the program acts as
  the user who is logged in at the console. With nobody logged in, the panel refuses.
- The panel shows a link (a symbolic link, a junction or another reparse point) and never enters it. The program refuses a path
  that goes through a link.
- Changing files is off until the remote user allows it as well (`--allow modify`, or **m** in the settings). The program does
  not overwrite a file: a name that is there already makes that item fail. It does not change the root of a disk, the system
  folders, the folder of the program, and its key and settings files. Delete moves the item to the trash and never deletes it for
  good. When the trash cannot take the item, the item stays.
- The program writes each use of the panel in its window as one line with the time: who listed what, who took what, who chose a
  folder, who changed what, and each refusal ([File activity](#file-activity)).

**The service of Windows**

- The service runs the program as the system, so the viewer reaches the login screen and the prompts of Windows (UAC). Whoever
  has the line and its token gets in at any time, with nobody at the remote computer. Keep the line private.
- The service keeps a copy of `adhoc-remotedesk.settings` in its folder. To change the token, press **5**, then **9**, and turn
  the service off and on again with **8**. The remote user then sends you the new line.
- The service keeps `host.key`, `adhoc-remotedesk.settings` and the file of the line in its folder for the system and the
  administrators alone. Other users of the computer cannot read them.
- **Ask for admin rights** starts the program again as administrator. The program hands the token and the relay password to the new
  process in a temporary file, which the new process reads and removes, and not on the command line, which other programs of the
  computer can read.
- **Ctrl+Alt+Del** uses the library `sas.dll` of Windows. The program loads it from the folder `System32` only.
- The service shows no window: the remote user sees no news of who connects, and no line of the file activity. Its log is
  `adhoc-remotedesk-service.log`, in
  `C:\Program Files\AdHoc RemoteDesk`.
- Files pasted from the page go to `C:\ProgramData\AdHoc RemoteDesk\pasted`, where every user of the computer can read them. The
  program keeps the last two pastes there, and removes the older ones.

## When something goes wrong

If the program crashes on Windows, its window shows what went wrong and stays open until you press **Enter**. The program also
writes the report to `adhoc-remotedesk-crash.log` beside the program, or to `%TEMP%` if it cannot write beside itself. The report
shows:

- what failed,
- the library where it failed,
- the calls that led there.

If that library is not in the program's folder, it belongs to Windows or to another program, such as a VPN or an antivirus. If
it does not belong to Windows, turn that other program off and start AdHoc RemoteDesk again. If the window says that the library
is a layered provider of Winsock (an LSP), turning the other program off does not help. Do the steps that the window gives.
When you report a crash, attach the log file.

The tables below list what you can see on the page, in the program's window and on a phone. The page shows its messages under the
picture, beside its parts, or in its bar.

**Any way**

| The page says | Why | What to do |
|:--|:--|:--|
| `The machine does not answer` | The address does not reach the remote computer, or the program does not run there | Check the address and the port.<br>From another network, use way ②, ③ or ④ |
| `Refused: a wrong token.` | The token does not match | Copy the token again.<br>For way ③, copy the whole line again |
| `Refused: too many wrong tokens` | 5 wrong tokens in a row from your address, or very many wrong tokens from all addresses | Wait a minute |
| `Refused: the machine has as many viewers as it takes.` | 8 viewers are connected already | Wait until a viewer leaves |
| `The machine answers with another key` | The remote computer has a new key file, or a different computer answers at that address | If the key changed on purpose, press **Forget the key of this machine** |
| `That is not a line of the remote computer: …` | You pasted something else into the field on the arrow | Paste the whole line that the program printed, for example `192.168.1.20:8765/K7QM2XHP9RTA4WZD8CNE-24NDRCK9` |
| `The token is missing: …` | The field has only the address, without `/` and the token | Paste the whole line that the program printed |

**Way ③**

| What you see | Why | What to do |
|:--|:--|:--|
| The page does not get in, and the program waits | The line is from an earlier start of the program.<br>Or the remote computer slept for a minute or more, and the relay no longer keeps its port | The remote user starts the program again and sends the new line.<br>The remote user turns sleep off |
| The program says `AdHoc Relay: no port of meeting from …` | A wrong password or key.<br>Or a wrong port of requests (a line of a fixed port with its own port in it).<br>Or the relay blocks the remote computer's address after wrong keys | Copy the relay line again from the AdHoc Relay page on the router, because its password or port can change.<br>See [AdHoc Relay](https://github.com/AdHoc-Protocol/AdHocRelay#when-something-goes-wrong) |
| Several quick reconnects, then no connection | AdHoc Relay blocks an address for 10 minutes after 5 connections shorter than 20 seconds from the same address and port. Several quick reconnects in a row can reach this limit | Wait 10 minutes.<br>Or use another way |

**Way ④, on the page**

| The page says | Why | What to do |
|:--|:--|:--|
| `Direct connection: this device and the remote computer will not meet directly` | Your device's network gives it a new port for each address, as mobile networks do. The remote computer's router lets in only what it asked for.<br>The page finds this when it makes its line, and the program finds it at its start, before the meeting | Use way ③.<br>Or connect your device to Wi-Fi.<br>Or forward a port to the remote computer on its router |
| `Direct connection: the remote computer answered none of the checks` | The remote computer's router, or a firewall on the remote computer, lets in nothing that the remote computer did not ask for.<br>Above this message, the log shows each address of the remote computer, the checks sent there and the checks answered | Use way ③.<br>Or forward a port to the remote computer on its router |
| `Direct connection: the checks of the remote computer came, none of its answers did` | Something between your device and the remote computer lets traffic through in one direction only | Use way ③ |
| `Direct connection: the addresses met, the encrypted channel did not open` | The program gave up this meeting because it was stopped, 15 minutes passed, or the answer is for an earlier line | Press **Make the line** and send the new line |
| `This answer is to a line made before: …` | An answer (`rd1a.…`) came, but this page did not make a line, because someone reloaded the page after it made the line | Press **Make the line** and send the new line |
| `The direct connection is lost: make a new one.` | The way ④ connection broke | Press **Make the line** and send the new line |
| The statistics line on the page ends with `pointer and sound: stream` | The datagram channel is not open. The browser does not support WebRTC data channels, or the page and the program are not of the same release | Use a browser that supports WebRTC data channels.<br>Use the page that the program gives.<br>Nothing is lost: the session works on the stream |

**Way ④, in the program's window**

| What you see | Why | What to do |
|:--|:--|:--|
| The program says `Not a line of the page` | Something else was pasted into the program's window | Paste the page's whole line, `rd1o.…` |
| The program says `None of the 11 public STUN servers answers` at its start, or `No public STUN server answered` at a meeting | The remote computer reaches no STUN server. It has no internet, or a firewall blocks UDP | Only a page in the same network can meet the remote computer then.<br>Use way ① or ③ |
| The program shows no line of its own and asks for the page's line at once | The router does not speak UPnP, NAT-PMP or PCP, or has them off.<br>Or the router is behind the provider's NAT (CGNAT) or behind another router | Use [two lines](#way-4-two).<br>Or turn on UPnP in the router's settings.<br>Or use way ③ |
| The program says `The router gave another port` | The router restarted and gave a new port | Send the new line that the program shows |
| The internet line does not connect from the same network | The router does not pass connections to its own address back into the network | In that network, press **1** on the page.<br>Paste the internet line with the remote computer's address in that network and port 8765: see [One line](#way-4-one) |
| The program says `The router of this computer is strict` at its start | The router's NAT gives a different port for each server | A page at home or in an office meets the remote computer.<br>A phone in a mobile network needs way ③ |
| The program says `The router of this computer lets in only what it asked for` at its start | The router drops traffic from an address and port that the remote computer did not send to. STUN servers answered from another of their addresses, as the program asked, and nothing came through | The same as in the row above.<br>A page at home or in an office meets the remote computer.<br>A phone in a mobile network needs way ③ |
| The program says `This page will not meet this computer directly` | The router is as in the two rows above, and the page's network gives it a new port for each address | Use way ③, or the page on Wi-Fi |

**The page**

| What you see | Why | What to do |
|:--|:--|:--|
| The page opened from an `https://` site does not connect | Such a page can connect only to `wss://`, but the program speaks `ws://` (it encrypts by itself) | Open the page from the disk or from an `http://` site |
| The login fails, and the page says that the connection is closed | The page and the program are of different releases, and they do not work together | Use the page that the program gives, because the program serves its own page.<br>A saved copy of the page file must come from the same release as the program |
| A low frame rate on a large display | The remote computer's graphics card has no video encoder | Turn on **Fit** and make your window smaller |

**A phone**

| What you see | Why | What to do |
|:--|:--|:--|
| `✋ The phone does not let you control it yet` | Control is off in the phone's accessibility settings.<br>Some phones, Xiaomi among them, turn it off when a new version of the app is installed | The remote user turns it on, see [What to allow on the phone](#what-to-allow-on-the-phone) |
| The control switch is grey | Android restricts an app installed from a file | **Settings → Apps → AdHoc RemoteDesk → ⋮ → Allow restricted settings**, then turn on the switch |
| The page no longer shows the phone's screen | The phone locked, or someone stopped the showing from the system bar. The app's notification says so | Open AdHoc RemoteDesk on the phone and press **Show this screen** again |
| The marks do not show | **Display over other apps** is off for AdHoc RemoteDesk | In the app, press **Allow** beside **Marks over the screen** |
| A pasted picture does not appear | The app in front does not take pictures in that field | Paste the picture into an app that takes pictures, for example a messenger or notes |
| An app's screen is black on the page | The app hides its screen from capture, for example a bank, payment or password app | Nothing helps, because Android lets no program see that screen |

## Limits

**Computers**

- Without the service, the program cannot reach the login screen, Ctrl+Alt+Del or the Windows confirmations (UAC), because it
  runs in the remote user's session. With the service ([Start with Windows](#start-with-windows)) it can.
- The service is of Windows only. On Linux and macOS, the program does not start by itself with the system.
- Privacy is of Windows 10, version 2004, and later only.
- The program keeps the computer from sleeping by itself while it runs. A sleep asked by hand, or a closed lid, it cannot stop:
  a sleeping computer lets nobody in, but Wake-on-LAN can wake it.
- On Linux, the graphics card encodes the video when its driver offers VA-API. Without VA-API, the processor encodes it, so a
  large display gets fewer frames per second. Windows does the same when the graphics card has no video encoder.
- On Windows, the program turns off QuickEdit mode of its console while it runs, and turns it back on when the program ends. So a
  click or a selection with the mouse in the window does not stop the program.
- On Linux with Wayland, **Fit** does nothing and the marks do not show.
- On Linux with X11 and on macOS, touch works as the mouse.
- Your microphone plays through the remote computer's speakers, so programs on the remote computer do not hear it as a
  microphone.
- On Linux, a picture copied on the remote computer reaches the page within a second, because the program checks the clipboard
  at intervals.

**The file panel: changes**

- A request changes at most 256 items. A viewer has one change at a time, and a change that runs more than 10 minutes is stopped.
- A change never overwrites. A move or a copy into a folder where the name is already there fails for that item.
- A folder cannot go into itself. A link, a junction and another reparse point is not followed: a copy of a folder that has one
  inside fails, and the program removes what it had copied.
- A move from one disk to another is a copy, a check of the count and of the bytes, and then a delete of the source to the trash.
  When the trash refuses, the program removes the copy and the source stays.
- On Windows, Delete uses the recycle bin of the disk of the item. The item must be on a fixed disk, its path must be shorter
  than 259 characters (the other actions of the panel take paths up to 4096 characters, see below), the bin must be on, and the
  item must fit in the bin. After the call the program checks that the item is
  gone and that the bin has a record of it. When one check fails, the answer is a failure, and the program never deletes for good.
  The check may not work when the program runs as the service of Windows, because the shell of Windows does not support services.
- On Linux, macOS and Android, a move that must not overwrite checks the name first and then moves, so a file made in that moment
  by another program can be overwritten.
- A phone has no trash, so Delete does not work on it.

**Phones**

- The phone needs Android 10 or later. Android asks for permission to show the screen at each start, and stops the showing when
  the phone locks.
- The lock screen and the system screens that hide from accessibility take no input. Apps that hide their screen show as black.
- A phone has no pointer that hovers, so the mouse moves only while its button is down. The keyboard types text, not keys.
- Files do not go by the clipboard of a phone that is the remote computer: Android has no list of files there. Use the file
  buttons.

**Everywhere**

- The sound takes about 128 kbit/s while something plays, the microphone about 32 kbit/s. Silence is not sent.
- The clipboard carries text, pictures (PNG, up to 16 MB) and files.
- Wake-on-LAN needs another computer of the same network with the program running, and Wake-on-LAN turned on for the network
  card of the computer to wake.
- The receive folder and **Save here** with a folder work only in Chrome and Edge on a computer. Elsewhere the files come as
  downloads, one by one.
- The label near the pointer, and the drop on a folder under it, need a remote computer with Windows.

**The file panel: lists, names and transfers**

- Each answer of a listing has 500 entries at most, and fewer when the names are long: the names of an answer have about
  128 KiB at most. The viewer asks for the next part until the answer says there are no more.
- A folder of more than 50 000 entries is not listed. A listing that takes more than 5 seconds stops.
- A viewer can have 4 listing requests in the panel at one time, and all viewers together 32. The program answers the others with
  a busy answer, and the panel says **The machine is busy. Try again in a moment.**
- A path has 4096 characters at most and 64 parts at most. A name has 255 characters at most. A path has `/` between the parts.
  On Windows it starts with a drive letter, such as `C:/`. A name with `<>:"|?*`, a name that ends with a dot or a space, and a
  name of a device (such as `CON` or `NUL`) are not names of files for the panel.
- A name with a control character or a mark of direction, and a name of more than 255 characters, shows with the mark � in place
  of each such character. The panel cannot open that file or folder.
- A folder taken from the panel, and the files of a paste from the remote computer, have 100 000 files at most, and no limit of
  bytes: the disk of your device says when it is full. A folder of more files is refused, and a paste of more files sends the
  first 100 000. The panel does not take a whole disk. A group of files goes in one transfer, and a second transfer cannot start
  until the first ends.
- A new folder is made with a name that is free. If the name is taken, the panel says so and makes nothing.
- The panel starts with the disks and the shortcuts (Desktop, Downloads, Documents, Pictures) of the user at the console.

**The ways**

- Way ② rarely works on mobile data, because the operator does not give the phone a public address.
- Way ③ works on IPv4 only, as AdHoc Relay does. The remote computer must not sleep (see [Through AdHoc Relay](#way-3)). With
  a dynamic port, the line changes at each start of the program: only a fixed port keeps it through a restart.
- Way ④ with one line works on IPv4 and TCP only, on the port of `--listen`. If the program asks the router by UPnP, the router
  can give a different port outside, and the line shows that port.
- Way ④ with two lines needs a new pair of lines for each viewer and after each break. It has no relay (TURN), so these cases
  need way ③:
  - two symmetric NATs,
  - a phone in a mobile network and a router that lets in only what it asked for.

## Building

GitHub builds everything. Each run of [`build.yml`](.github/workflows/build.yml) makes:

- the program for Windows, Linux and macOS, each with its encryption library beside it,
- the installer for each Windows program, and the `.deb` package for Debian and Ubuntu,
- `THIRD_PARTY_NOTICES.md` and `SHA256SUMS.txt`, the SHA-256 of each file of the release,
- the Android app (`android/`), with the program as its library, for the ABIs arm64-v8a, armeabi-v7a and x86_64,
- the page.

When a push to `main` passes every build, the workflow publishes the results as the release of the version in
`host/Cargo.toml` (`v1.0.0`). A new version gets a release of its own. When the same version is built again, the new files
replace the files of its release.

To build locally:

```text
cd host
cargo build --release --locked     the program: host/target/release/adhoc-remotedesk

cd viewer
npm ci
npm run build                      the page: viewer/AdHocRemoteDesk.html, one file; viewer.html with viewer.js beside it
npm run pictures                   the pictures of this README: docs/*.svg
```

`--locked` and `npm ci` build with the versions in `host/Cargo.lock` and `viewer/package-lock.json`, and fail when a lock file
does not fit its manifest. To take newer versions, run `cargo update` in `host` or `npm update` in `viewer`. Then run
`node packaging/notices.mjs` from the root of the repository, to make `THIRD_PARTY_NOTICES.md` and `third-party/` again.

The build of the program also puts the encryption library beside the program. It takes the file from the release that
`host/adhoc-crypto.lock` trusts, and checks the SHA-256 of the file. When the hash is not the listed one, the build stops and
deletes the file. To trust a newer release of adhoc-crypto, check its commit and its files, put its hashes and its commit in
`host/adhoc-crypto.lock` (the header of that file tells how), and test the build on each system. Three variables of the environment
change this:

| Variable | What it does |
|:--|:--|
| `ADHOC_CRYPTO=off` | The build fetches no library: put your own library beside the program |
| `ADHOC_CRYPTO_URL` | The build fetches the library from this address, such as your own build of it. It does not check the file, unless `ADHOC_CRYPTO_SHA256` gives the hash |
| `ADHOC_CRYPTO_SHA256` | The hash of 64 hexadecimal digits that the file must have, in place of the hash in `host/adhoc-crypto.lock` |

On Linux, install these libraries before you build the program:

```text
sudo apt-get install pkg-config clang libclang-dev libpipewire-0.3-dev libspa-0.2-dev libpulse-dev nasm
```

<details>
<summary>The Android app and its signing</summary>

To build the Android app, you need the [Android NDK](https://developer.android.com/ndk) and
[cargo-ndk](https://github.com/bbqsrc/cargo-ndk). The encryption library comes from its own release and goes beside the program,
under the name that the app loads. The script `packaging/adhoc-crypto.sh` takes the file from the release that
`host/adhoc-crypto.lock` trusts, and checks its SHA-256:

```text
cd host
cargo ndk -t arm64-v8a --platform 29 rustc --lib --release --crate-type cdylib
cp target/aarch64-linux-android/release/libadhoc_remotedesk.so ../android/src/main/jniLibs/arm64-v8a/
sh ../packaging/adhoc-crypto.sh fetch adhoc-crypto-android-arm64.so ../android/src/main/jniLibs/arm64-v8a/libadhoc-crypto-0.1.so

cd android
gradle assembleRelease             the app: android/build/outputs/apk/release/
```

The workflow signs the release APK with the key from the repository secrets: `ANDROID_KEYSTORE`, `ANDROID_KEYSTORE_PASSWORD`
and `ANDROID_KEY_ALIAS`. As a result, a new version installs over the previous one. Without these secrets, a debug key signs the
APK.

</details>

After you change the key table (`keymap/dom_code_data.inc`), run `node keymap/gen.mjs`.

<details>
<summary>The folders and files</summary>

- [`RemoteDesk.cs`](RemoteDesk.cs): the description of the protocol that the program and the page use.
- [`host/`](host): the program, in Rust.
  - `src/relay.rs`: way ③, the relay line, and what the program does with a connection after the meeting. The meeting itself is
    in the AdHoc runtime, in `protocol/lib/network/TCP/relay.rs`.
  - `src/portmap.rs`: way ④, the router's port, by UPnP, NAT-PMP and PCP.
  - `src/direct.rs`: way ④, WebRTC by [str0m](https://github.com/algesten/str0m).
- [`viewer/`](viewer): the page, in TypeScript.
  - `src/direct.ts`: way ④.
  - `src/scene.ts`: the page's picture, in a hand-drawn style made with [Rough.js](https://roughjs.com), with text in the
    [Coming Soon](https://fonts.google.com/specimen/Coming+Soon) font.
- [`android/`](android): the phone app, in Kotlin. It captures the screen and the sound with MediaProjection, controls the phone
  through its accessibility service (`ControlService.kt`), and draws the marks over other apps. The program is the app's library,
  `libadhoc_remotedesk.so`, built from `host/` (`src/android/`).
- [`keymap/`](keymap): the keyboard key table.
- [`docs/`](docs): the pictures of this README. `npm run pictures` draws them from the page's own code, so they show the page as
  it is and move by themselves, as the page does.

</details>

<a id="generate"></a>

<details>
<summary>Generate the protocol code again</summary>

After you change `RemoteDesk.cs`, generate the protocol code again with AdHocAgent:

```text
AdHocAgent RemoteDesk.cs generated
```

AdHocAgent puts the code into `host/protocol` and `viewer/protocol` by the routes in `generated/RemoteDesk.md`. In a fresh copy
of the repository, that file has no routes yet. To add them:

1. At the end of the `Machine` line, add `[](/<folder of the repository>/host/protocol/)`.
2. At the end of the `Viewer` line, add `[](/<folder of the repository>/viewer/protocol/)`.
3. In the same file, turn on the rustfmt step: change its `regexp-off` to `regexp`.
4. Run AdHocAgent on `RemoteDesk.md`.

The `generated/` folder stays out of the repository, because its paths belong to one computer.

</details>

<details>
<summary>Video, sound and the Web Worker</summary>

Video and sound use hand-written code, not the generated packs, so that a frame or a packet allocates no memory:

- `Machine.VideoPacket` on both sides: `Frame` in `host/src/video.rs` and in `viewer/src/worker/video.ts`.
- `AudioPacket` on the page: `Sound` in `viewer/src/worker/sound.ts`.

The codec and the speed of the video follow the viewers:

- `Viewer.Hello.codecs` lists the codecs that the page decodes. For each display, `host/src/video.rs` takes the best codec that
  the encoders of the platform (`codecs()` in `host/src/<platform>/video.rs`) and all its viewers have. `Machine.VideoFormat.codec`
  tells the page which one it gets.
- `Congestion` in `host/src/video.rs` sets the bitrate from the round trip times that the viewers report.
  `Viewer.VideoControl.max_kbps`
  is the limit that the **Data** button sets.

`RemoteDesk.cs` lists these packs after `--` in the comments of the hosts. The program names its type in the `_allocator` block
of `host/protocol/gen/machine.rs`, and an edited block stays when AdHocAgent generates the code again.

The page's connection runs in a Web Worker (`viewer/src/worker/`). The page itself keeps the screen, the buttons and the input
(`viewer/src/*.ts`). `npm run build` puts both into `viewer.js`, and then puts `viewer.js` into `AdHocRemoteDesk.html`.

</details>

## License

AdHoc RemoteDesk is licensed under the [PolyForm Shield License 1.0.0](LICENSE).

You can use it, change it and give it to others for any purpose, except to provide a product that competes with it. Competition is
judged by function: a product that does the same work competes, also when it is free of charge.

The protocol runtime in `host/protocol/lib` and `viewer/protocol/lib` has the same license. The code that AdHoc generated (the `gen`
folders) has no restriction. The third-party parts keep their own licenses.

Third-party software in the program, the page and the app, and its licenses: [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).
