# AdHoc RemoteDesk

<p align="center">
<a href="../../README.md">English</a> ·
<a href="README.zh-CN.md">简体中文</a> ·
<b>繁體中文</b> ·
<a href="README.ja.md">日本語</a> ·
<a href="README.ko.md">한국어</a> ·
<a href="README.de.md">Deutsch</a> ·
<a href="README.fr.md">Français</a> ·
<a href="README.es.md">Español</a> ·
<a href="README.pt.md">Português</a> ·
<a href="README.it.md">Italiano</a>
</p>

在瀏覽器中檢視並控制一台電腦或一支手機。遠端電腦可以執行 Windows、Linux、macOS 或 Android。您這一端不必安裝任何東西：頁面在
Chrome 或 Edge 中執行，電腦、平板或手機都可以。連線採用端對端加密。

AdHoc RemoteDesk 是屬於您自己的 TeamViewer 或 AnyDesk。它提供同樣的遠端協助，但中間沒有任何公司。
遠端電腦執行一個程式（手機則執行一個應用程式），而您開啟一個頁面。頁面與程式會自行找到彼此：在同一個網路中、經由網際網路、
經由您自己的中繼，或是直接連線。

| | TeamViewer、AnyDesk 等類似軟體 | AdHoc RemoteDesk |
|:--|:--|:--|
| 誰幫您連線 | 該公司的伺服器，依裝置 ID 連線 | 沒有任何第三方：頁面與程式直接會合，或經由您自己架設的中繼 |
| 連線需要什麼 | 該服務提供的 ID 和密碼 | 程式印出的連線碼，其中含有權杖 |
| 您的裝置上 | 他們的應用程式 | 在電腦或手機的 Chrome 或 Edge 中開啟一個頁面：只有一個檔案，`AdHocRemoteDesk.html` |

圖中，您的裝置與遠端電腦各自位於一台路由器之後。螢幕、聲音、剪貼簿和檔案會傳到您這裡，而您的鍵盤、滑鼠、觸控和麥克風則傳到遠端電腦。

![您在瀏覽器中檢視並控制遠端電腦，連線經由網際網路](../overview.svg)

> [!IMPORTANT]
> **AdHoc RemoteDesk 是以 [AdHoc](https://github.com/AdHoc-Protocol/AdHoc-protocol) 打造的，AdHoc 是一個網路程式碼產生器。
> 沒有 AdHoc，就不會有這個專案。**
>
> 一個約 780 行的 C# 檔案，也就是位於儲存庫根目錄的 [`RemoteDesk.cs`](../../RemoteDesk.cs)，描述了整個網路層。AdHoc 根據這個檔案，
> 產生約 79 000 行的 Rust 和 TypeScript 網路程式碼。
>
> **任何人都可以擴充這個通訊協定，並在大約五分鐘內加入任何功能。** 請見[以 AdHoc 打造](#built-with-adhoc)。

## 功能

- **檢視與控制。** 您可以看到螢幕，並使用鍵盤、滑鼠和最多十指的觸控。大螢幕可以逐像素檢視，也可以用兩指縮放。
- **雙向聲音。** 您的裝置播放遠端電腦的聲音，遠端電腦的喇叭則播放您的麥克風。
  聲音經過壓縮（Opus），所以即使經由網際網路也很清楚。
- **雙向剪貼簿。** 在一端複製文字、圖片或檔案，在另一端貼上。
- **雙向檔案。** 把檔案傳到遠端電腦，或讓遠端使用者為您選擇一個檔案。
- **現場不需要有人。** 程式可以作為服務隨 Windows 啟動。如此一來，在重新啟動之後、在登入畫面、在 Windows 的提示視窗（UAC）中，
  遠端電腦前即使沒有人，您也能連線。
- **重新啟動與喚醒。** 從頁面重新啟動遠端電腦，並在它恢復後再次連線。透過同一網路中的另一台電腦，喚醒睡眠中的電腦（Wake-on-LAN）。
- **隱私。** 在您操作期間，遠端電腦的螢幕會對坐在那裡的人變黑，它本機的滑鼠和鍵盤也不會有作用（Windows）。
- **由遠端使用者決定。** 遠端使用者選擇檢視者可以做什麼：控制、剪貼簿、檔案、聲音、麥克風、隱私、重新啟動。
- **在螢幕上繪製。** 直接向遠端使用者標示該點哪裡，不必再用說的。您畫的線條、圓圈和箭頭會自行淡出。
- **同時多個。** 一台電腦最多可以讓 8 位檢視者連線，其中一位進行控制。一個頁面可以容納多台電腦：以分頁、並排拼貼、浮動視窗，
  或是各自獨立的視窗呈現。
- **手機，雙向都行。** Android 手機和其他遠端電腦一樣，您可以檢視並控制它，包括它的「返回」、「主畫面」和「最近使用的應用程式」按鍵。
  手機也可以作為您的裝置：用手機瀏覽器中的頁面控制一台電腦。一列按鍵提供手機沒有的按鍵（Ctrl、Alt、Win、Esc、F1-F12）。
- **中間沒有公司。** 頁面與程式直接會合，或經由您自己架設的中繼。兩者之間的所有資料都經過加密（[Noise](https://noiseprotocol.org/)），
  只有持有權杖的人才能進入。
- **用相機讀取連線碼。** 程式也會把它的連線碼顯示為 QR code。手機上的頁面用相機讀取這個 QR code，
  並以您取的名稱記住這台電腦。下次只要按一下就能再次連線。
- **中繼也能通往其他伺服器。** 在方式 ③ 中，中繼可以改為通往 Windows 遠端桌面、SSH 或任何其他連接埠，而不是 AdHoc RemoteDesk。
  這時您要用各伺服器自己的程式來連線。

<a id="built-with-adhoc"></a>

## 以 AdHoc 打造

AdHoc RemoteDesk 之所以可行，要歸功於 [AdHoc](https://github.com/AdHoc-Protocol/AdHoc-protocol)。AdHoc 是二進位通訊協定的程式碼產生器。
您用一個 C# 檔案描述整個系統的網路層，然後 AdHoc 會用您選擇的語言產生網路程式碼。

AdHoc RemoteDesk 有一個這樣的檔案，[`RemoteDesk.cs`](../../RemoteDesk.cs)。它描述了程式、頁面、它們之間的每一則訊息，以及工作階段的順序。
AdHoc 根據這個檔案產生：

- 程式的 Rust 網路程式碼（Android 應用程式使用同一份程式碼），
- 頁面的 TypeScript 網路程式碼，
- 二進位訊息：在線路上體積很小，而且兩端逐位元組完全一致，
- 加密：Noise XX 交握、金鑰檢查和權杖，
- 傳輸：WebSocket、TCP，以及在 AdHoc Relay 的會合。

**請閱讀通訊協定的描述：[`RemoteDesk.cs`](../../RemoteDesk.cs)。** 它位於儲存庫的根目錄。其中的註解說明了每個部分，
所以即使您不認識 AdHoc，也能讀懂。

**然後和產生出來的程式碼對照。** 把描述檔和產生的程式碼並排開啟。描述檔中的每個 pack，在 Rust 中成為一個 struct，
在 TypeScript 中成為一個 class，欄位和註解都相同：

| 在 `RemoteDesk.cs` 中 | 在 Rust 中，供程式使用 | 在 TypeScript 中，供頁面使用 |
|:--|:--|:--|
| pack `Viewer.Hello`，即登入 | [`viewer_hello.rs`](../../host/protocol/gen/__/viewer_hello.rs) | [`Viewer_Hello.ts`](../../viewer/protocol/gen/__/Viewer_Hello.ts) |
| 所有的 pack | [`host/protocol/gen/__/`](../../host/protocol/gen/__/) | [`viewer/protocol/gen/__/`](../../viewer/protocol/gen/__/) |
| 連線 `Session` 及其狀態 | [`host/protocol/gen/session/`](../../host/protocol/gen/session/) | [`viewer/protocol/gen/Session/`](../../viewer/protocol/gen/Session/) |
| AdHoc 的執行階段：socket、WebSocket、Noise、中繼 | [`host/protocol/lib/`](../../host/protocol/lib/)、[`host/src/lib_extra/`](../../host/src/lib_extra/) | [`viewer/protocol/lib/`](../../viewer/protocol/lib/) |

| 部分 | 行數 | 由誰撰寫 |
|:--|--:|:--|
| `RemoteDesk.cs`，網路層的描述（含註解） | 約 780 | 人 |
| Rust 和 TypeScript 的網路程式碼 | 約 79 000 | AdHoc |
| 螢幕、聲音、輸入和頁面 | 約 25 000 | 人 |

沒有 AdHoc 的話，人必須把網路程式碼寫兩次，一次用 Rust，一次用 TypeScript。之後每次變更，還得讓兩份程式碼保持同步，
因為只要錯一個位元組，連線就會中斷。有了 AdHoc，一次變更只需在描述檔中修改幾行，AdHoc 就會為兩端重新產生程式碼。

### 五分鐘新增一項功能

任何人都可以擴充通訊協定，並在大約五分鐘內加入自己需要的功能。您不必手寫任何網路程式碼。
例如，要讓頁面向程式傳送一則簡短的備註，全部步驟如下：

1. **在 [`RemoteDesk.cs`](../../RemoteDesk.cs) 中**，在傳送訊息的那一方加入一個訊息類別。備註由頁面傳送，
   所以這個類別放進 `Viewer`：

   ```csharp
   public class Note { [D(+256)] string text; }
   ```

2. **在同一個檔案中**，把名稱 `Viewer.Note` 加到工作階段狀態 `Working` 的清單中。這樣，工作階段開啟期間，頁面就能傳送這則訊息。
3. **用 AdHocAgent 重新產生程式碼**：請見[重新產生通訊協定程式碼](#generate)。AdHoc 會為兩端寫出新的程式碼。
4. **在一端傳送訊息，在另一端接收。** 頁面呼叫 `send_Viewer_Note`。程式把自己的處理函式加到 `on_receive_d::Viewer_Note`。

訊息以二進位且加密的方式傳送，兩端都會檢查它的大小（`text` 最多 256 個字元）。

**您也要開發自己的網路程式嗎？** 用一個檔案描述它的網路層，然後讓 [AdHoc](https://github.com/AdHoc-Protocol/AdHoc-protocol) 來寫程式碼。

## 目錄

| 章節 | 內容 |
|:--|:--|
| [快速開始](#quick-start) | 下載與安裝。<br>控制電腦、控制手機，或用手機控制 |
| [首次啟動](#the-first-start) | 在各系統上，遠端使用者首次啟動時要允許什麼 |
| [程式的設定](#settings-of-the-program) | 檢視者可以做什麼。<br>隨 Windows 啟動：現場沒有人也能連線 |
| [如何連線](#how-to-connect) | 哪一種方式適合您。<br>每種方式的逐步說明與圖片 |
| [連線時](#when-you-connect) | 加密、金鑰、權杖 |
| [您的電腦](#your-computers) | 手機讀取連線碼的 QR code。<br>頁面以名稱記住電腦：按一下即可連線 |
| [工作階段中](#in-a-session) | 工具列、繪製、多位檢視者、多台電腦 |
| [Android](#android) | 手機作為遠端電腦、要在手機上允許什麼、手機作為您的裝置 |
| [程式選項](#program-options) | 供主控台、指令碼或服務使用的選項 |
| [安全性](#safety) | 誰能進入，以及什麼資料存放在哪裡 |
| [出問題時](#when-something-goes-wrong) | 頁面和程式的訊息，以及該怎麼做 |
| [限制](#limits) | 哪些功能無法使用，以及在哪裡 |
| [建置](#building) | 給開發人員 |
| [授權條款](#license) | 產品的授權條款 |

<a id="quick-start"></a>

## 快速開始

<a id="download"></a>

### 下載

從[最新版本](https://github.com/AdHoc-Protocol/AdHocRemoteDesk/releases/latest)下載您需要的檔案：

| 適用於 | 檔案 |
|:--|:--|
| 執行 Windows 的遠端電腦 | [`adhoc-remotedesk-windows-x64.zip`](https://github.com/AdHoc-Protocol/AdHocRemoteDesk/releases/latest/download/adhoc-remotedesk-windows-x64.zip) |
| 執行 32 位元 Windows 的遠端電腦 | [`adhoc-remotedesk-windows-x86.zip`](https://github.com/AdHoc-Protocol/AdHocRemoteDesk/releases/latest/download/adhoc-remotedesk-windows-x86.zip) |
| 執行 Windows on ARM 的遠端電腦 | [`adhoc-remotedesk-windows-arm64.zip`](https://github.com/AdHoc-Protocol/AdHocRemoteDesk/releases/latest/download/adhoc-remotedesk-windows-arm64.zip) |
| 執行 Linux 的遠端電腦 | [`adhoc-remotedesk-linux-x64.tar.gz`](https://github.com/AdHoc-Protocol/AdHocRemoteDesk/releases/latest/download/adhoc-remotedesk-linux-x64.tar.gz) |
| 執行 macOS（Apple 晶片）的遠端電腦 | [`adhoc-remotedesk-macos-arm64.tar.gz`](https://github.com/AdHoc-Protocol/AdHocRemoteDesk/releases/latest/download/adhoc-remotedesk-macos-arm64.tar.gz) |
| 執行 macOS（Intel）的遠端電腦 | [`adhoc-remotedesk-macos-x64.tar.gz`](https://github.com/AdHoc-Protocol/AdHocRemoteDesk/releases/latest/download/adhoc-remotedesk-macos-x64.tar.gz) |
| 執行 Android 10 或更新版本的遠端手機或平板 | [`AdHocRemoteDesk.apk`](https://github.com/AdHoc-Protocol/AdHocRemoteDesk/releases/latest/download/AdHocRemoteDesk.apk) |
| 您的裝置：電腦、平板、手機 | [`AdHocRemoteDesk.html`](https://github.com/AdHoc-Protocol/AdHocRemoteDesk/releases/latest/download/AdHocRemoteDesk.html)：頁面，單一檔案 |

請把程式解壓縮到它專屬的資料夾。放在程式旁邊的加密函式庫是程式的一部分，所以請不要把函式庫移到別處。發行版本還有 `SHA256SUMS.txt`，內含每個檔案的 SHA-256，可用來檢查下載的檔案。您也可以自行建置所有檔案，請見[建置](#building)。

您只需要 Windows 遠端桌面、SSH 或其他連接埠經由中繼連線，而不需要 AdHoc RemoteDesk 嗎？那麼小型的
[AdHoc Relay](https://github.com/AdHoc-Protocol/AdHocRelay#any-port-of-the-server) 指令碼單獨就能辦到，您不必另外安裝任何東西。
程式 `adhoc-remotedesk` 也能做到同樣的事：請見[給其他伺服器用的中繼](#relay)。

<a id="macos-not-opened"></a>
在 macOS 上，用瀏覽器下載的 `adhoc-remotedesk` 無法以按兩下啟動：macOS 會顯示 **"adhoc-remotedesk" Not Opened: Apple could not verify "adhoc-remotedesk" is free of malware**（意思是：Apple 無法驗證「adhoc-remotedesk」不含惡意軟體）。

<details>
<summary>macOS：如何啟動程式</summary>

瀏覽器會為它下載的每個檔案加上標記。只有用 Apple Developer ID 簽署過的程式，macOS 才會開啟帶有標記的程式。
但是 `adhoc-remotedesk` 沒有簽署。

最簡單的方法是用終端機下載程式，而不是用瀏覽器。`curl` 不會為下載的內容加上標記，所以 macOS 不會阻擋程式。
一行指令就能下載程式、解壓縮並啟動：

- Apple 晶片（M1、M2 及更新的型號）：

  ```bash
  mkdir -p ~/adhoc-remotedesk && cd ~/adhoc-remotedesk && curl -L https://github.com/AdHoc-Protocol/AdHocRemoteDesk/releases/latest/download/adhoc-remotedesk-macos-arm64.tar.gz | tar -xz && ./adhoc-remotedesk
  ```

- Intel：

  ```bash
  mkdir -p ~/adhoc-remotedesk && cd ~/adhoc-remotedesk && curl -L https://github.com/AdHoc-Protocol/AdHocRemoteDesk/releases/latest/download/adhoc-remotedesk-macos-x64.tar.gz | tar -xz && ./adhoc-remotedesk
  ```

下次要啟動程式時，請在終端機輸入 `~/adhoc-remotedesk/adhoc-remotedesk`。或者在您的家目錄中的 `adhoc-remotedesk` 資料夾裡，
按兩下 `adhoc-remotedesk`。再執行一次同樣的指令，就會把程式更新到最新版本。

如果您已經用瀏覽器下載了程式，請在訊息視窗中按下 **Done**（完成）。然後採用以下其中一種方法：

- 移除程式資料夾上的標記。這會一次移除程式及其函式庫上的標記。在終端機中輸入
  `xattr -dr com.apple.quarantine `（結尾要有一個空格），把程式的資料夾拖進視窗，然後按下 **Return**：

  ```bash
  xattr -dr com.apple.quarantine ~/Downloads/adhoc-remotedesk-macos-arm64
  ```

- 或者不使用終端機：開啟「系統設定 > 隱私權與安全性」（System Settings > Privacy & Security）。在最下方的 **"adhoc-remotedesk" was blocked** 旁，按下
  **Open Anyway**（仍要打開），然後輸入您的密碼。接著 macOS 可能會用同樣的方式阻擋加密函式庫：請對函式庫再做一次相同的操作。

❌ 在較新的 macOS 上，按右鍵再選 **Open**（打開）已無法讓程式通過。

</details>

### 安裝

[下載](#download)的檔案可以直接執行，所以不需要安裝程式。每個系統也都有一個安裝程式或指令碼，
可以把程式放到定位，並隨您的工作階段啟動。它們的原始碼在 [`packaging`](../../packaging) 資料夾中。

**Windows。** 下載 `adhoc-remotedesk-windows-x64-setup.exe`，並以系統管理員身分執行。32 位元 Windows 請用
`adhoc-remotedesk-windows-x86-setup.exe`。Windows on ARM 請用 `adhoc-remotedesk-windows-arm64-setup.exe`。安裝程式沒有簽署，
所以 SmartScreen 可能會顯示 **Windows 已保護您的電腦**（Windows protected your PC）：按下 **其他資訊**（More info），再按 **仍要執行**（Run anyway）。安裝程式會：

- 把程式及其函式庫複製到 `C:\Program Files\AdHoc RemoteDesk`，並加入一個「開始」功能表項目。這個項目每次啟動時都會要求系統管理員權限，
  因為程式把它的金鑰存放在自己旁邊；
- 為私人網路和網域網路上的 TCP 和 UDP 連接埠 `8765` 加入一條 Windows 防火牆規則。Windows 只有在使用者啟動程式時才會詢問防火牆的事。
  服務不會被詢問，所以需要這條規則；
- 依您的要求建立服務（[隨 Windows 啟動](#start-with-windows)）。

解除安裝程式會移除程式、服務和規則，但會保留金鑰和設定。當它問是否連同這些也一併刪除時，請按 **Yes**（是）。
若要變更規則所用的連接埠，請以系統管理員身分執行程式資料夾中的 `firewall.ps1`，
例如 `powershell -ExecutionPolicy Bypass -File firewall.ps1 -Action Add -Port 9000`。

若要靜默安裝或解除安裝，請使用下列選項。`/TASKS` 指定要執行的工作：`firewall`、`service`、`elevate`、
`desktopicon`。

```text
adhoc-remotedesk-windows-x64-setup.exe /VERYSILENT /SUPPRESSMSGBOXES /NORESTART /TASKS="firewall,service"
"C:\Program Files\AdHoc RemoteDesk\unins000.exe" /VERYSILENT /SUPPRESSMSGBOXES /NORESTART /PURGE
```

`/PURGE` 也會刪除金鑰和設定。請不要使用 `/DIR`：服務一律從
`C:\Program Files\AdHoc RemoteDesk` 執行。

**Linux。** 在 Debian 和 Ubuntu 上，下載 `adhoc-remotedesk-linux-x64.deb` 並安裝。然後啟動程式，或開啟它的服務：

```bash
sudo apt install ./adhoc-remotedesk-linux-x64.deb
adhoc-remotedesk
systemctl --user enable --now adhoc-remotedesk
```

這個服務是使用者的服務，不是系統的服務。它隨您的圖形化工作階段啟動，因為程式要擷取那個工作階段的螢幕和輸入。
系統的服務沒有工作階段，無法做到這一點。在沒有人坐著的電腦上，請開啟桌面的自動登入。要提供給對方的連線碼在
`journalctl --user -u adhoc-remotedesk` 中。請把[選項](#program-options)寫在 `~/.config/adhoc-remotedesk/options` 中，放在同一行，例如
`ADHOC_OPTIONS=--relay Tr7kQ2xZp4Lm9sWd>router.example.org:40000>`。程式把金鑰和設定存放在
`~/.local/share/adhoc-remotedesk`。其他發行版請解壓縮 `adhoc-remotedesk-linux-x64.tar.gz`，並在其資料夾中執行 `./install.sh`。
它會為您安裝，或用 `sudo` 為所有使用者安裝。只有加上 `--enable` 時，它才會開啟服務。

**macOS。** 解壓縮 `adhoc-remotedesk-macos-arm64.tar.gz`（Intel 請用 `-x64`），並在其資料夾中執行 `./install.sh`。它會把程式放進
`~/Library/Application Support/AdHoc RemoteDesk`，並加入一個在登入時啟動的代理程式。只有加上 `--enable` 時，它才會啟動這個代理程式。
首次啟動需要[首次啟動](#the-first-start)所述的權限：**螢幕錄製**（Screen Recording）和**輔助使用**（Accessibility）。

### 控制電腦

遠端電腦與您的裝置位於同一個住家或辦公室時，請依照這些步驟連線。

1. **在遠端電腦上**，按兩下 `adhoc-remotedesk`（Windows 上是 `adhoc-remotedesk.exe`）。程式會開啟它的視窗，
   並詢問您要如何連線。
2. **在遠端電腦上**，按下方式的數字：同一個住家或辦公室請按 **1**。只要按下這個鍵就是答案，所以後面不要再按 **Enter**。

   ```text
    🧭 How will the viewer reach this computer?

       1  🏠  From this network   the same home or office
       2  🌍  From the internet   this computer or its router has a public address
       3  🤝  Relay               AdHoc Relay on a router of yours
       4  ⚡  Direct              nothing to set up

    Press 1, 2, 3 or 4 › 1  🏠 From this network
   ```

   程式會把連線碼顯示在框中，並放進剪貼簿。連線碼包含頁面需要的一切：位址、連接埠，以及 `/` 之後的權杖。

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

3. **在遠端電腦上**，把連線碼貼到訊息中，傳給要連線的人。
4. **在您的裝置上**，用 Chrome 或 Edge 開啟 `AdHocRemoteDesk.html`。
5. **在您的裝置上**，按下遠端電腦所按的那個數字，這裡是 **1**。
6. **在您的裝置上**，把連線碼照原樣貼到來自遠端電腦的那個箭頭上的欄位中。這個欄位的標籤是
   **它的連線碼傳給您：貼到這裡**。

   頁面會立即連線，您不必再按任何鍵。如果是您手動輸入連線碼，則按下 **Enter** 即可連線。

貼上連線碼之後，頁面看起來像這樣：

![頁面上的方式 1：連線碼已貼上，頁面連到同一網路中的遠端電腦](../page-1-ready.svg)

圖中顯示您所選方式的進行情況。它畫出您的電腦、遠端電腦、它們的路由器，以及兩者之間的東西：同一個網路用房屋表示，網際網路用雲表示。
顏色代表各部分的狀態：

- **橙色**：頁面在等待這個部分。
- **藍色**：這個部分正在進行中，光點沿著它的路徑移動。
- **綠色**：這個部分已完成，脈衝沿著它的路徑雙向流動。
- **淡色**：這個部分出了問題，它的脈衝停止。旁邊的文字會說明該檢查什麼。

[如何連線](#how-to-connect)中的方式 ②、③ 和 ④ 各有自己的圖片。在頁面上，圖片下方的 **詳細過程** 會展開每個步驟的記錄：位址、時間，以及 STUN 伺服器的回應。

❌ 只有位址是不夠的，因為沒有權杖，遠端電腦不會讓任何人進入。請傳送完整的連線碼，或是同時傳送位址和權杖。

程式的視窗會記住您的答案，所以下次只要按 **Enter** 就夠了。在方式 ③ 中，中繼的連線碼只需貼上一次：也就是 AdHoc Relay 頁面所複製的那一行，
例如 `Tr7kQ2xZp4Lm9sWd👉router.example.org:40000👉`。之後程式會再次提供它。程式把它記住的內容存放在程式旁邊的
`adhoc-remotedesk.settings` 中。視窗會在程式執行期間保持開啟，關閉視窗就會停止程式。

如果兩者在同一個住家或辦公室，這樣就完成了。若是從另一個網路連線，請見[如何連線](#how-to-connect)，其中說明了四種方式。

### 控制手機

1. **在手機上**，安裝 `AdHocRemoteDesk.apk` 並開啟它。Android 會詢問一次是否允許來自這個來源的應用程式。
2. **在手機上**，像在電腦上一樣選擇方式，然後按下 **Show this screen**。
3. **在手機上**，在 Android 的視窗中選擇**整個螢幕**（the entire screen），然後按下 **Start**。
4. **在手機上**，把連線碼傳給要連線的人。連線碼會立即放進手機的剪貼簿，連線碼下方的 **Share** 可以把它交給通訊軟體。
5. **在您的裝置上**，開啟頁面，按下該方式的數字，並貼上連線碼。您會看到手機的螢幕。
6. **在手機上，一次就好**，遠端使用者要在手機的設定中允許兩件事。這樣您就能控制手機並在上面繪製。
   請見[要在手機上允許什麼](#what-to-allow-on-the-phone)。

### 用手機控制

在您手機或平板的 Chrome 中開啟 `AdHocRemoteDesk.html`，並像在電腦上一樣貼上遠端電腦的連線碼。

如果您就在遠端電腦旁邊，手機可以用相機讀取連線碼：

1. **在您的手機上**，按下連線碼欄位旁的 **📷 掃描**。
2. **在您的手機上**，把相機對準程式在連線碼下方顯示的 QR code。
3. **在您的手機上**，頁面會問 **這是哪台電腦？**：輸入一個名稱。頁面會以這個名稱記住這台電腦，請見[您的電腦](#your-computers)。

在手機上，工具列會配合窄螢幕調整，您的手指就是觸控，兩指可以縮放。請見
[手機作為您的裝置](#a-phone-as-your-device)。

<a id="the-first-start"></a>

## 首次啟動

在某些系統上，遠端使用者首次啟動時必須允許螢幕分享。Android 每次啟動都會再問一次：

| 遠端電腦的系統 | 遠端使用者要做什麼 |
|:--|:--|
| Windows | 不用做什麼。<br>當 Windows 詢問 `adhoc-remotedesk` 是否可以接收連線時，選擇允許 |
| 使用 X11 的 Linux | 不用做什麼 |
| 使用 Wayland 的 Linux | 在桌面的對話方塊中允許分享螢幕和輸入。<br>程式會記住這個答案 |
| macOS | 在「系統設定 > 隱私權與安全性」（System Settings > Privacy & Security）中，為程式開啟**螢幕錄製**（Screen Recording）和**輔助使用**（Accessibility）。<br>然後再次啟動程式 |
| Android | 每次啟動都允許顯示螢幕，因為 Android 每次都會詢問。<br>只需一次：在無障礙設定中開啟控制，並讓應用程式顯示在其他應用程式上層，以便顯示您繪製的標記 |

<a id="settings-of-the-program"></a>

## 程式的設定

在程式的視窗中，第一個問題出現時按 **5** 進入設定。按下數字可以開啟或關閉某個項目，按 **9** 則產生新的權杖。按 **Enter** 返回。
程式把設定和權杖存放在程式旁邊的 `adhoc-remotedesk.settings` 中。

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

**檢視者可以做什麼（1-7）。** 遠端使用者關閉（⛔）的項目，程式會拒絕，頁面也不會提供。關閉 **1** 之後，您只能觀看。
從命令列或指令碼使用 `--deny` 可以達到同樣的效果（請見[程式選項](#program-options)）。如果程式是由服務執行的，
變更要等您用 **8** 把服務關閉再開啟之後才會生效。

**Browse（0，瀏覽）。** 這個項目一開始是關閉的。開啟後，控制電腦的檢視者就能使用頁面的檔案面板：
它可以開啟電腦的磁碟和資料夾、建立資料夾、從電腦取走檔案和資料夾，並為它傳送的檔案選擇資料夾。只有在項目 **3** 開啟時，Browse 才有作用。
程式以在本機主控台登入的使用者的權限進行讀取和寫入。從命令列或指令碼使用 `--allow browse` 可以達到同樣的效果。

**Change（m，變更）。** 這個項目一開始是關閉的。開啟後，控制電腦的檢視者還可以對它在檔案面板中看到的檔案和資料夾進行重新命名、移動、複製和
刪除。只有在 **Browse** 開啟時，Change 才有作用，若沒有開啟，選單會這樣告知。刪除是把項目放進本機登入的使用者的資源回收筒，絕不會永久刪除。
從命令列或指令碼使用 `--allow browse,modify` 可以達到同樣的效果。

<a id="file-activity"></a>
**File activity（f，檔案活動）。** 程式為每一個檔案事件印出一行，在每一種語言中都是英文：時間（時、分、秒）、檢視者、完整路徑、大小和結果。
事件包括：列出資料夾、收到檔案、傳出檔案、建立資料夾、重新命名項目、移動、複製或刪除項目、貼上檔案，以及每一次拒絕。
當檢視者離開，或停止控制電腦時，程式會印出它的檔案活動總計：多少個資料夾、檔案和位元組，以及被拒絕了多少次。程式保留最後
5000 行。在這個選單中按 **f**，或在程式執行時按 **F**，就能再次印出這些內容。檢視者所選的名稱會經過清理後再顯示：控制字元、
會讓文字反向的字元和換行，都會顯示為取代字元，所以名稱無法偽造出一行假的記錄。程式只把這些行寫在它自己的視窗中。
Windows 的服務沒有視窗，所以這些行在那裡會遺失，程式也不會為它們保留檔案。在服務下，服務的記錄檔有其他的訊息。

<a id="start-with-windows"></a>
**Start with Windows（8，隨 Windows 啟動），僅限 Windows。** 程式會成為 Windows 的服務。如此一來：

- 它會隨 Windows 啟動，在任何人登入之前就開始執行，如果它停止了，會自行再次啟動。
- 您可以看到並控制登入畫面和 Windows 的提示視窗（UAC）。⋯ 選單中的 **Ctrl+Alt+Del** 也能使用。
- 它使用程式保存的權杖，所以連線碼在每次啟動之間保持不變。
- 您可以從頁面重新啟動遠端電腦，並在它恢復後再次連線，現場不需要有人。

開啟的方法：

1. **遠端使用者**先選擇方式（**1**、**2**、**3** 或 **4**），並啟動程式一次。服務會以那個方式啟動它。
2. **遠端使用者**按 **5**，再按 **8**，並在 Windows 的提示視窗中確認。
3. **程式**把自己複製到 `C:\Program Files\AdHoc RemoteDesk`，並在那裡建立服務。它會顯示連線碼，並放進剪貼簿。
4. **遠端使用者**把連線碼傳給您一次。重新啟動之後它也保持不變。

若要關閉，請再按一次 **5**，然後按 **8**。服務把它做的事寫在 `C:\Program Files\AdHoc RemoteDesk` 中的
`adhoc-remotedesk-service.log`。

✅ 在方式 ③ 搭配[固定連接埠](#way-3)、在方式 ①，以及在位址不變的方式 ② 中，連線碼在重新啟動之後保持不變。

❌ 使用兩條連線碼的方式 ④，需要遠端電腦前有人貼上頁面的連線碼，所以在現場沒有人時無法運作。

<a id="new-token"></a>
**New token（9，新的權杖）。** 程式在首次啟動時產生它的權杖並保存下來，所以連線碼中的權杖不會改變。當先前提供出去的連線碼不應再讓任何人進入時，
請按 **9**。程式會產生新的權杖，並在下次啟動時顯示新的連線碼。如果程式是由服務執行的，請用 **8** 把服務關閉再開啟。

<a id="how-to-connect"></a>

## 如何連線

連線有四種方式。哪一種適合您，取決於遠端電腦和您的裝置各在什麼地方。請在這個表中找出您的情況：

| 方式 | 何時使用 | 要設定什麼 | 您在頁面上貼的連線碼 |
|:--|:--|:--|:--|
| [1️⃣ 同一網路](#way-1) | 兩個裝置在同一個住家、同一間辦公室，或同一個 Wi-Fi | 不用設定 | `192.168.1.20:8765/K7QM2XHP9RTA4WZD8CNE-24NDRCK9` |
| [2️⃣ 經由網際網路](#way-2) | 遠端電腦有公開位址，或它的路由器把一個連接埠轉送給它 | 轉送一個連接埠 | `203.0.113.7:8765/K7QM2XHP9RTA4WZD8CNE-24NDRCK9` |
| [3️⃣ 經由 AdHoc Relay](#way-3) | 兩個裝置都在 NAT 之後，而且沒有人能轉送連接埠 | 一台中繼，只需設定一次 | `router.example.org:41933/K7QM2XHP9RTA4WZD8CNE-24NDRCK9` |
| [4️⃣ 直接連線](#way-4) | 兩個裝置都在 NAT 之後，而且您沒有中繼 | 不用設定 | 遠端電腦的路由器開放連接埠時，是 `203.0.113.7:8765/K7QM2XHP9RTA4WZD8CNE-24NDRCK9`。<br>否則是 `rd1a.…`，即程式對您頁面連線碼的回覆 |

在方式 ①-③，以及使用一條連線碼的方式 ④ 中，是您的裝置向遠端電腦發起連線。在使用兩條連線碼的方式 ④ 中，頁面與程式則是互相伸出手去連線。

每種方式都需要權杖。在方式 ①-③，以及使用一條連線碼的方式 ④ 中，權杖在連線碼裡，位於 `/` 之後。請把完整的連線碼，
照程式印出的樣子貼到頁面上。在使用兩條連線碼的方式 ④ 中，程式的回覆帶有權杖。

手機應用程式以磚塊按鈕的形式提供同樣的四種方式。步驟相同，只是在手機上，遠端使用者要點一下
**Show this screen**，而不是啟動程式。應用程式會把連線碼放進手機的剪貼簿，**Share** 也可以把它傳出去。

✅ 您可能要在拿到連線碼之後的幾小時或幾天才連線。那麼遠端電腦必須保持開機，程式也要持續執行。程式執行時，會自行防止電腦進入睡眠。
螢幕可以變暗，這不會讓程式停止。手動要求的睡眠或闔上螢幕，仍會讓電腦進入睡眠，而睡眠中的電腦不會讓任何人進入：
[Wake-on-LAN](#your-computers) 可以喚醒它。

<a id="way-1"></a>

### 1️⃣ 同一網路

當您的裝置和遠端電腦在同一個網路中時，請用這個方式：同一個住家、同一間辦公室，或同一個 Wi-Fi。

1. **遠端使用者**啟動 `adhoc-remotedesk` 並按 **1**。程式會印出這個網路的連線碼，並放進剪貼簿，
   例如 `192.168.1.20:8765/K7QM2XHP9RTA4WZD8CNE-24NDRCK9`。
2. **遠端使用者**把連線碼傳給您。權杖就在其中。
3. **您**在頁面上按 **1**，並把連線碼貼到箭頭上的欄位中。頁面就會連線。

如果遠端電腦同時位於多個網路中（有線網路和 Wi-Fi，或是 VPN），程式只會印出它在其中一個網路的位址。要找出它在另一個網路的位址：

- **Windows**：在終端機中執行 `ipconfig`，找到 `IPv4 Address` 那一行，例如 `192.168.1.20`。
- **Linux**：執行 `ip -4 addr`，找到 Wi-Fi 或有線網路的 `inet` 那一行。
- **macOS**：開啟「系統設定 > 網路 > 正在使用的連線 > 詳細資訊」（System Settings > Network > the connection in use > Details）。

如果您的裝置位於那個另一個網路中，遠端使用者要把那個位址放進連線碼，取代印出的位址。

✅ 當 Windows 詢問 `adhoc-remotedesk` 是否可以接收連線時，遠端使用者要為私人網路允許它。

❌ 訪客用的 Wi-Fi 通常會把裝置彼此隔開：請使用主要的 Wi-Fi。

<a id="way-2"></a>

### 2️⃣ 經由網際網路

當遠端電腦可以透過公開位址連到時，請用這個方式。這可以是電腦本身的位址，例如租用的伺服器就有。也可以是它的路由器的位址，
由路由器把連接埠 8765 轉給電腦。

1. **在遠端電腦的路由器上**，開啟它的網頁（通常是 `http://192.168.1.1`）。把 TCP 連接埠 `8765` 轉送到遠端電腦的位址，
   例如 `192.168.1.20`。這個選單叫做 Port Forwarding、Virtual Servers 或 NAT。
2. **找出公開位址。** 路由器會在它的狀態頁面上顯示。或者在遠端電腦上開啟任何「我的 IP 是什麼」網站。
3. **遠端使用者**啟動 `adhoc-remotedesk`，按 **2**，並在防火牆中允許程式，公用網路也要允許。
4. **程式**向 STUN 伺服器詢問公開位址。然後印出帶有該位址的連線碼，並放進剪貼簿。
   如果沒有得到回應，程式印出的連線碼中會帶有 `<public address>`。遠端使用者要把步驟 2 得到的位址放在它的位置：
   `203.0.113.7:8765/K7QM2XHP9RTA4WZD8CNE-24NDRCK9`。
5. **遠端使用者**把連線碼傳給您。
6. **您**在頁面上按 **2**，並把連線碼貼到箭頭上的欄位中。頁面就會連線。

✅ 有公開位址的伺服器不需要路由器。只要它的防火牆開放連接埠 8765 即可。

如果遠端電腦的路由器不讓頁面進入，頁面會把遠端電腦標示為連不到，並詢問
`無法連通：其路由器上的連接埠是否已轉發，其位址是否為公開位址？`

![方式 2：遠端電腦的路由器不讓頁面進入，頁面說明該檢查什麼](../page-2-broken.svg)

❌ 有時網路業者不會給路由器自己的公開位址（CGNAT）。那麼路由器頁面上的位址，會和「我的 IP 是什麼」所顯示的位址不同，
轉送也就無法運作。請改用方式 ③。

<a id="way-3"></a>

### 3️⃣ 經由 AdHoc Relay

當遠端電腦和您的裝置都在 NAT 之後，而且沒有人能轉送連接埠時，請用這個方式。兩個裝置都不需要公開位址或轉送的連接埠。
兩者只需要連得到一台中繼：一台 OpenWrt 路由器，或是一台
[安裝了 AdHoc Relay](https://github.com/AdHoc-Protocol/AdHocRelay#install) 的 Linux 伺服器。中繼會讓兩個裝置會合。

**您需要什麼：一條中繼連線碼。** 中繼的擁有者會給遠端使用者一行內容，包含程式需要的一切：

- 中繼的密碼，或金鑰，
- 中繼的位址，
- 中繼的請求連接埠。

例如 `Tr7kQ2xZp4Lm9sWd👉router.example.org:40000👉`。在路由器上，AdHoc Relay 頁面會複製這一行：**Ports**，然後 **Copy**。
在 Linux 電腦上，`sudo adhoc-relay lines` 會把它印出來。

程式接受任何 [AdHoc Relay 的連線碼](https://github.com/AdHoc-Protocol/AdHocRelay#the-lines)。第一種形式是
**① 每次啟動時分配的連接埠**，適用於位址不會改變的中繼：

```text
Tr7kQ2xZp4Lm9sWd👉router.example.org:40000👉
```

使用這條連線碼，程式每次啟動時都會用密碼綁定一個連接埠。因此，它傳給您的連線碼
`router.example.org:41933/…` 每次啟動都不一樣。

**動態連接埠或固定連接埠。** 中繼以兩種方式之一，把會合用的連接埠交給程式：

- **動態連接埠**：中繼連線碼中有中繼的密碼。程式每次啟動都會得到新的連接埠，所以遠端使用者每次都要傳給您新的連線碼。
- **固定連接埠**：中繼連線碼中有[固定連接埠](https://github.com/AdHoc-Protocol/AdHocRelay#fixed-ports)的金鑰，由中繼的擁有者提供。
  程式每次啟動都得到同一個連接埠，所以連線碼保持不變。您一再連到那個連接埠，總是會連到同一台電腦。

✅ 請搭配[由 Windows 作為服務啟動的程式](#start-with-windows)使用固定連接埠。這樣您可以重新啟動遠端電腦，並在現場沒有人時再次連線。
重新啟動之後，服務會啟動程式，而連線碼不變。

<details>
<summary>中繼連線碼的其他形式及其規則</summary>

**② [固定連接埠](https://github.com/AdHoc-Protocol/AdHocRelay#fixed-ports)**，形式相同，但放的是該連接埠的金鑰：

```text
Fx2pL8wNq7Rk3mZa👉router.example.org:40000👉
```

程式用金鑰在請求連接埠上進行綁定，中繼則回覆該金鑰對應的連接埠。因此，程式傳給您的連線碼
`router.example.org:41000/…` 在每次啟動時位址和連接埠都相同。[使用者](https://github.com/AdHoc-Protocol/AdHocRelay#users)的金鑰
也放在同一個位置，取代密碼。

**③ 中繼的位址[會改變](https://github.com/AdHoc-Protocol/AdHocRelay#a-relay-whose-address-changes)**：

```text
Tr7kQ2xZp4Lm9sWd🌐Rk8mP2qLx3Vb7NtY👉198.51.100.9:40000🌐40000👉
```

這裡密碼之後是 🌐，而不是 👉。它告訴程式去讀取中繼的位址：

- 在兩個 🌐 符號之間：一個讀取金鑰、👉，以及保存位址的中繼和它的連接埠。您也可以在那裡原樣貼上固定位址的中繼為這台中繼所給的連線碼：
  `✏️Wk3vB9xQm5Tz2Lpe👀Rk8mP2qLx3Vb7NtY👉198.51.100.9:40000`。
  程式會保留讀取金鑰和那台中繼，並省略寫入金鑰。
- 在最後一個 🌐 之後：中繼的請求連接埠，40000。

💡 當您只用位址來指定中繼時，程式會在它傳給您的連線碼下方，顯示一次這種形式，並填入請求連接埠。

程式在 198.51.100.9、連接埠 40000 讀取位址。它每 30 秒再讀取一次位址，並跟隨它的變化。如果連線碼指定了多台保存位址的中繼，
各自夾在自己的 🌐 符號之間，程式會依序詢問它們。

位址改變時，它傳給您的連線碼不會改變：

```text
🌐Rk8mP2qLx3Vb7NtY👉198.51.100.9:40000🌐41933👉/K7QM2XHP9RTA4WZD8CNE-24NDRCK9
```

每次連線時，頁面先透過 HTTP 在 198.51.100.9 讀取位址，然後連到那個位址的連接埠 41933。為此，保存位址的中繼必須能透過 HTTP 回應：
在那台中繼上設定 **Settings > Ports > Reads over HTTP**
（[從瀏覽器讀取](https://github.com/AdHoc-Protocol/AdHocRelay#a-read-from-a-browser)）。預設是關閉的。
程式在顯示連線碼之前，會先透過 HTTP 讀取一次。當沒有任何中繼回應時，連線碼是 `<its address now>:41933/…`，
位址改變時就會有新的連線碼。程式會告訴您如何讓連線碼保持不變。

若用固定連接埠的金鑰取代密碼，連線碼中的連接埠在每次啟動時都是 41000。

✗ 透過 HTTPS 開啟的頁面無法用 HTTP 讀取。對這樣的頁面，程式會再顯示第二條連線碼，其中是目前的位址。

**連線碼的規則。** 中繼連線碼對所有接受它的程式都是同一種形式：這個程式、AdHoc Relay 伺服器指令碼，以及任何其他程式。
每個程式讀取連線碼的方式都相同：

- 密碼或金鑰是 16 個字母和數字。
- 中繼是一個名稱或 IPv4 位址。
- 連接埠是 1…65535，前面不可有零。當連線碼沒有指定連接埠時，連接埠是 40000。
- 結尾的 👉 可以省略。
- 您可以把 👉 和 🌐 分別輸入成 `>` 和 `@`，就像 `lines.tsv` 的案例所寫的那樣。程式會保留並顯示 emoji。

所有案例都在 [AdHoc Relay 的 `docs/lines.tsv`](https://github.com/AdHoc-Protocol/AdHocRelay/blob/main/docs/lines.tsv) 中。
`host/src/lines.tsv` 是該檔案的副本，程式依照檔案所述處理每個案例。會合本身來自產生通訊協定所用的
AdHoc 執行階段（`host/protocol/lib/network/TCP/relay.rs`）。對於相同的金鑰，程式傳給中繼的位元組，
和 [`docs/vectors.tsv`](https://github.com/AdHoc-Protocol/AdHocRelay/blob/main/docs/vectors.tsv) 所示的相同。

</details>

**步驟：**

1. **遠端使用者**啟動 `adhoc-remotedesk` 並按 **3**。
2. 程式會詢問中繼通往哪裡。**遠端使用者**按 **1**，AdHoc RemoteDesk。**2**（Windows 遠端桌面）和 **3**（另一個連接埠）請見
   [給其他伺服器用的中繼](#relay)。
3. 第一次時，程式會詢問中繼。**遠端使用者**照中繼擁有者給的樣子，貼上中繼連線碼。
4. **程式**顯示給您的連線碼，放進剪貼簿，並立即開始等待您。
5. **遠端使用者**透過聊天或郵件，把帶有權杖的連線碼傳給您。
6. **您**在頁面上按 **3**，並把完整的連線碼，照收到的樣子貼到箭頭上的欄位中。頁面就會連線。

在步驟 3 中，遠端使用者貼上中繼連線碼之後，程式不會再問其他問題。程式會記住這條連線碼，所以下次只要按 **Enter** 就夠了。在步驟 4 中，程式會顯示這些內容：

```text
 📨 Send this line to whoever connects:
    ╭──────────────────────────────────────────────────────────╮
    │  router.example.org:41933/K7QM2XHP9RTA4WZD8CNE-24NDRCK9  │
    ╰──────────────────────────────────────────────────────────╯
 📋 It is in your clipboard already: just paste it into a message.

 👀 Waiting for whoever connects…
```

頁面連線時，會畫出連線的路徑：經由網際網路向上到中繼，再向下回到遠端電腦：

![頁面上的方式 3：連線碼經由網際網路向上到中繼，再向下回到遠端電腦](../page-3-connecting.svg)

**資料經過哪裡。** 首先，頁面與程式在中繼會合。資料在中繼的核心中通過，就像轉送的連接埠一樣。然後頁面與程式會嘗試繞過中繼直接會合。
它們的做法和[方式 ④](#way-4)一樣，只是它們在加密的工作階段中傳送各自的兩條連線碼，所以沒有人需要手動傳送連線碼：

- 當它們會合時，工作階段會移到直接連線的路徑上，中繼不再傳送任何資料。
- 當它們無法會合時，例如位於兩個對稱式 NAT 之後，工作階段會留在中繼上。
- 當這個頁面有 2 次會合，或所有頁面共有 8 次會合正在進行時，程式不會開始新的會合，工作階段會留在中繼上。
- 當直接連線的路徑中斷時，頁面會再次經由中繼連線，並再次嘗試直接連線。
- 工作階段走直接連線時，指標和聲音可以以資料包傳送：請見[資料包通道](#way-4-datagrams)。

頁面的工具列會顯示目前的方式：**直接連線**或**經由中繼**。

✅ 遠端使用者要用私人訊息傳送連線碼，因為任何拿到連線碼的人，都可以嘗試其中的權杖。

**提供中繼的其他方式。** 遠端使用者也可以只輸入中繼的位址。這時程式會詢問密碼或金鑰（16 個字元）。從命令列或指令碼，請使用這個指令：

```text
adhoc-remotedesk --relay 'Tr7kQ2xZp4Lm9sWd👉router.example.org:40000👉'
```

請把中繼連線碼放在引號中。沒有引號的話，代替 👉 輸入的 `>` 會被當成 shell 的重新導向。在 PowerShell 以及 Linux 和 macOS 的 shell 中請用單引號，
在 `cmd` 中請用雙引號。

在手機上，請把中繼連線碼貼到中繼欄位中。應用程式會把密碼或金鑰移到它自己的欄位。

**連線碼能用多久。** 只要程式在執行，連線碼就有效：幾天或幾週，即使遠端電腦前沒有人也一樣。程式啟動之後，它不再需要任何東西，
也不需要任何人在那裡按任何鍵。

程式等待時，會在中繼上佔著一個連接埠（它綁定了這個連接埠），並用敲門封包（小型封包）讓連接埠保持開啟。
每次會合之後，程式會立即再次敲門，並在同一個連接埠等待。如果連線中斷，頁面會再次撥打同一條連線碼，並在那裡與遠端電腦會合。
第二位檢視者也使用同一條連線碼。

以下情況會讓連線碼失效，或產生新的連線碼：

- **程式停止，或遠端電腦進入睡眠。** 中繼會在最後一次敲門之後，把連接埠保留一分鐘（AdHoc Relay 的 Hold 設定，`wait`）。
  之後它會把連接埠給別人。程式會自行防止電腦進入睡眠，但手動要求的睡眠或闔上螢幕，仍會讓電腦進入睡眠。
- **中繼重新啟動，或它的密碼改變。** 程式會用同一個 ID（它在啟動時挑選的 8 個隨機位元組）自行再次綁定。
  如果中繼在這段期間沒有把連接埠給別人，連線碼就會保持不變。如果給了別人，程式會印出新的連線碼。
- **程式再次啟動。** 新的啟動會得到新的連接埠，所以也會有新的連線碼。但是當程式以系統管理員身分再次啟動時，它會用同一個 ID 綁定，
  並保留連接埠和連線碼。使用固定連接埠時，連線碼在新的啟動之後也會保持不變。

當程式印出新的連線碼時，也會把連線碼放進剪貼簿。遠端使用者要再次把新的連線碼傳給您。

<details>
<summary>程式何時會自行再次綁定</summary>

以下這些變化不會讓連線碼失效，因為程式會用同一個 ID 再次綁定：

- **中繼的位址改變**，而且中繼連線碼是讀取位址的形式。程式每 30 秒再讀取一次位址，用同一個 ID 在新的位址綁定，並在那裡得到同一個連接埠。
  帶有 🌐 的連線碼保持不變：頁面會自行讀取新的位址。含有位址的連線碼則會改變：程式會印出新的連線碼並再次放進剪貼簿，
  遠端使用者要再次把它傳給您。
- **遠端電腦的位址改變。** 中繼會拒絕來自該連接埠未曾綁定過的位址的敲門。這時程式會立即用同一個 ID 再次綁定，並得到同一個連接埠。
- **定期綁定。** 程式依中繼所說的頻率再次綁定（預設每 30 分鐘一次）。當連接埠連續三次拒絕它時，它也會再次綁定。

</details>

<details>
<summary>會合如何運作，逐步說明</summary>

| 步驟 | 誰 | 發生什麼 |
|:--|:--|:--|
| | 遠端使用者 | 啟動 `adhoc-remotedesk` 並按 **3**。第一次時，貼上中繼連線碼：中繼、它的密碼和位址在同一行中 |
| ① | 程式 | 在中繼的請求連接埠綁定一個連接埠。它送出金鑰的 ID、自己的 ID（這次啟動的 8 個隨機位元組），以及 8 個位元組的 HMAC。金鑰會對這兩個 ID，以及中繼所看到的程式位址，計算出 HMAC。<br>金鑰本身絕不會被傳送。<br>中繼回覆一個沒有其他人佔用的連接埠（連線碼中的 `41933`），交給該 ID。或者它回覆該金鑰的固定連接埠。<br>回覆中還說明了多久敲一次門、一次撥打嘗試持續多久，以及多久再綁定一次。金鑰會為回覆簽章，程式不接受沒有這個簽章的回覆 |
| ② | 程式 | 印出連線碼並放進剪貼簿 |
| ③ | 程式 | 每 20 秒向連接埠敲一次門，連它在撥打時也一樣。一次敲門是 16 個位元組的 HMAC，由 ID、連接埠和位址算出，每次綁定時重新計算。<br>從那時起，程式撥打這個連接埠：一次最長 31 秒的嘗試接著下一次。<br>它從同一個來源連接埠，依中繼給的時間撥打和敲門。因為程式是向外撥打，它自己的 NAT 會讓回覆進來。<br>只有敲過門的位址能在連接埠等待（從那個來源連接埠，當它的 NAT 保留連接埠時）。發現這個連接埠的陌生人，或是在同一個 NAT 之後的檢視者，絕不會取代程式的位置 |
| ④ | 遠端使用者 | 透過聊天或郵件，把帶有權杖的連線碼傳給您 |
| ⑤ | 您 | 在頁面上按 **3**，並把完整的連線碼，照收到的樣子貼到箭頭上的欄位中。頁面就會連線 |
| ⑥ | 中繼 | 在它的核心中，把兩次嘗試接成一條連線。從那時起，它像轉送的連接埠一樣傳遞資料 |
| ⑦ | 頁面與程式 | 檢查金鑰和權杖，然後顯示螢幕：請見[連線時](#when-you-connect)。中繼什麼也讀不到，因為資料在頁面與程式之間是加密的 |
| ⑧ | 頁面與程式 | 在工作階段中互相傳送各自的 WebRTC 連線碼，並嘗試直接會合。當它們會合時，頁面會在直接連線的路徑上重新登入，並離開中繼。當它們沒有會合時，工作階段會留在中繼上 |

[AdHoc Relay 的 README](https://github.com/AdHoc-Protocol/AdHocRelay#how-it-works) 說明了中繼如何讓連線穿過兩個 NAT。

</details>

<details>
<summary>為什麼用 AdHoc Relay，而不用 TURN 伺服器或 VPN</summary>

| | TURN 伺服器或 VPN | AdHoc Relay |
|:--|:--|:--|
| 各住家的轉送連接埠 | 沒有 | 沒有 |
| 傳輸途中的視訊 | 中間的程式接收它，再重新傳送 | 中繼的核心傳遞它，就像轉送的連接埠一樣。中間沒有任何程式 |
| 中間的負載 | 高：每個位元組都要處理 | 和轉送的連接埠一樣：每條連線一筆記錄，什麼都不複製。效能弱的路由器也能承載許多連線 |
| 中間需要什麼 | 一台依流量規模配置的伺服器 | 一台小型 Linux 伺服器，或有公開位址的住家 OpenWrt 路由器 |
| 速度 | 中繼的程式可能成為最慢的部分 | 只有到中繼和從中繼出來的網路才算數。沒有任何東西在等待程式 |

</details>

<a id="relay"></a>

#### 給其他伺服器用的中繼

中繼也可以通往遠端電腦上或它的網路中的另一個伺服器，而不是 AdHoc RemoteDesk。例如，它可以通往 Windows 遠端桌面、SSH 或 VNC 伺服器。
您要用那個伺服器自己的程式連線，而不是用頁面。在遠端電腦上，`adhoc-remotedesk` 只是把經由中繼進來的人接到那個伺服器，
並原封不動地傳遞位元組。頁面、權杖和 AdHoc RemoteDesk 的金鑰都不參與：由那個伺服器自己檢查是誰進來。

遠端使用者按 **3** 之後，程式會詢問中繼通往哪裡：

```text
 🤝 Use AdHoc Relay as the way to:
    1  🖥️  AdHoc RemoteDesk           the page of AdHoc RemoteDesk, as on the other ways
    2  🪟  Windows Remote Desktop     Remote Desktop Connection ( mstsc ): a long, strong password on the account is a must
    3  🔌  Another port               of this computer or of its network: you type which
```

| 按下 | 它通往 | 您用什麼連線 |
|:--|:--|:--|
| **1** | AdHoc RemoteDesk | 頁面，如上所述 |
| **2** | Windows 遠端桌面，位於遠端電腦的連接埠 3389 | 您電腦上的 **遠端桌面連線**（Remote Desktop Connection，`mstsc`）。<br>在**電腦**欄位中，輸入程式顯示的連線碼 `router.example.org:41933` |
| **3** | 遠端使用者輸入的連接埠：<br>遠端電腦上的 `22`，或它網路中的 `192.168.1.5:5900` | 那個伺服器的程式：<br>`ssh -p 41933 router.example.org`，或在 `router.example.org:41933` 使用 VNC 檢視器 |

從命令列或指令碼，請加上 `--forward`：

```text
adhoc-remotedesk --relay 'Tr7kQ2xZp4Lm9sWd👉router.example.org:40000👉' --forward 3389
```

這時程式顯示的連線碼不帶權杖，`router.example.org:41933`，並像方式 ③ 一樣等待。每次連線之後，它會在同一個連接埠再次等待，
等候下一條連線，或是中斷後的同一條連線。

程式同一時間最多把 64 條連線接到那台伺服器。已經接了 64 條時再來的連線會被關閉；在最初的 60 秒內任何方向都沒有位元組通過的連線也會被關閉。

使用 `adhoc-remotedesk` 時，這些伺服器的資料一律經過中繼。AdHoc Relay 的指令碼在雙方可以時會直接會合：遠端電腦上的
[AdHoc Relay Server](https://github.com/AdHoc-Protocol/AdHocRelay#any-port-of-the-server)，
以及您電腦上的 [AdHoc Relay Client](https://github.com/AdHoc-Protocol/AdHocRelay#adhoc-relay-client)，使用同一個權杖。

✅ 對 **2** 而言，遠端桌面必須是開啟的：Windows 專業版或更高的版本，**設定 > 系統 > 遠端桌面**（Settings > System > Remote Desktop）。Windows 家用版沒有遠端桌面：
請用 **1**。當連接埠 3389 沒有任何回應時，程式在啟動時會這麼說。

✅ 您登入所用的帳戶必須有密碼，因為遠端桌面不讓沒有密碼的帳戶進入。請把密碼設得很長：請見下方的警告。

✅ 在您可能連線的期間，遠端電腦要保持開機且清醒。睡眠中的電腦不會讓任何人進入。

> [!WARNING]
> 使用 **2** 之前，請為 Windows 帳戶設定一個很長的密碼。只要程式在等待，會合連接埠就一直是開放的，
> 而遠端桌面連線無法敲門。因此，任何撥打那個連接埠的人，都會到達 Windows 的登入畫面，就像在路由器上轉送連接埠 3389 一樣。
> 請預期會有人猜密碼。網際網路上的程式會嘗試每個位址的每個連接埠。當某個連接埠以遠端桌面的方式回應時，這些程式會嘗試帳戶名稱和密碼，
> 數以千計，日以繼夜。密碼是唯一擋住它們的東西：
>
> - 為帳戶使用專屬的長密碼：16 個字元或更多，或是四、五個隨機的單字。不要在其他任何地方使用它。
> - 不要用名為 Administrator、admin 或 user 的帳戶登入。這些名稱是最先被猜的。
> - 請保密連線碼，並在沒有人需要時停止程式。

AdHoc Relay 也會封鎖在該連接埠有超過 5 次短暫連線（被拒絕的密碼）的位址
（[防止猜測](https://github.com/AdHoc-Protocol/AdHocRelay#guard-against-guessing)）。但密碼仍是第一道防線。

<a id="way-4"></a>

### 4️⃣ 直接連線

當兩台電腦都在 NAT 之後，而且您沒有中繼時，請用這個方式。頁面與程式直接連線，中間沒有任何人。您不必安裝任何東西、轉送任何連接埠，
也不必租用任何東西。

**在遠端電腦上**，啟動程式並按 **4**。從命令列或指令碼，請使用這個指令：

```text
adhoc-remotedesk --direct
```

需要交換幾條連線碼，取決於遠端電腦的路由器：

| 遠端電腦的路由器 | 連線碼 | |
|:--|:--|:--|
| 在程式要求時為程式開放一個連接埠，而且有公開位址 | 一條：`address:port/token`，和方式 ② 相同 | [一條連線碼](#way-4-one) |
| 不開放連接埠，或沒有自己的公開位址 | 兩條：`rd1o.…` 交給遠端使用者，`rd1a.…` 傳回來 | [兩條連線碼](#way-4-two) |

程式在啟動幾秒後會自己找出是哪一種情況，並說明是哪一種。

<a id="way-4-one"></a>

#### 一條連線碼：路由器開放連接埠

程式會要求它的路由器把連接埠 8765 轉送給程式。這就是方式 ② 的連接埠轉送，只是由程式來做，而不是由人來做。路由器以三種通訊協定接受這類要求，
程式三種都支援：UPnP（多數家用路由器支援）、NAT-PMP 和 PCP。在這些通訊協定中，程式也會為同一個連接埠號碼要求 UDP。

接著程式會檢查路由器的位址是不是公開的，也就是路由器之前沒有網路業者的 NAT。當路由器已開放連接埠，而且它的位址是公開的時，
程式會顯示方式 ② 的連線碼：

```text
 📨 Send this line to whoever connects:
    ╭──────────────────────────────────────────────────╮
    │  203.0.113.7:8765/K7QM2XHP9RTA4WZD8CNE-24NDRCK9  │
    ╰──────────────────────────────────────────────────╯
 📋 It is in your clipboard already: just paste it into a message.

 🔁 If that line does not connect: paste here the line from the page ( rd1o.… ), then Enter
```

1. **遠端使用者**把這條連線碼傳給您。程式已經把它放進剪貼簿，其中帶有權杖。
2. **您**在頁面上按 **2**，因為這是方式 ② 的連線碼，並把連線碼貼在那裡。頁面就會連線。

從這裡開始，一切都和方式 ② 相同。不要為這條連線碼使用 **4**：在 **4** 中，回覆欄位要等頁面產生了它自己的連線碼之後才會顯示。

路由器會把連接埠保留一小時，而程式執行期間，它每半小時會再要求一次這個連接埠：

- 當您關閉程式（用 **Ctrl+C** 或關閉它的視窗）時，程式會關閉連接埠。
- 當程式在沒有關閉連接埠的情況下停止時，路由器會在一小時內撤銷這個連接埠。
- 只能永久保留連接埠的路由器，會一直保留這個連接埠，直到路由器重新啟動。
- 當路由器在重新啟動後給了另一個連接埠時，程式會印出新的連線碼。

✅ 當 Windows 詢問 `adhoc-remotedesk` 是否可以接收連線時，遠端使用者要允許它，公用網路也要允許。

✅ 沒有回應的路由器是關閉了 UPnP。它的網頁（通常是 `http://192.168.1.1`）有 UPnP 的開關，通常在「進階」或 NAT 底下。
或者改用兩條連線碼，這樣不需要 UPnP。

❌ 從同一個網路連線時，網際網路的連線碼可能無法連線，因為許多路由器不會把送往它自己位址的連線傳回內部網路。
在方式 ④ 中，程式不會為這個網路印出連線碼，但它也在等待方式 ① 的連線。所以在同一個網路中，請在頁面上按 **1**。
然後貼上網際網路的連線碼，並做兩處更改：改成遠端電腦在那個網路中的位址，以及連接埠 8765。`/` 之後的部分保持原樣，
例如 `192.168.1.20:8765/K7QM2XHP9RTA4WZD8CNE-24NDRCK9`。[方式 ①](#way-1)說明了如何找到那個位址。

當路由器沒有開放連接埠，或它自己的位址不是公開的（它之前還有網路業者的 NAT）時，請用兩條連線碼。

<a id="way-4-two"></a>

#### 兩條連線碼：頁面與程式透過 WebRTC 會合

頁面與程式透過 WebRTC 會合，就像瀏覽器中的視訊通話一樣。瀏覽器內建了 WebRTC，程式也有自己的 WebRTC。兩者都向公開的免費 STUN 伺服器，
詢問網際網路所看到的自己的位址。STUN 伺服器只會告訴電腦這個位址。螢幕和輸入在頁面與程式之間直接傳送。

您和遠端使用者要透過任何通訊軟體，手動交換兩條簡短的連線碼：

- 頁面的連線碼 `rd1o.…` 從您傳給遠端使用者。
- 程式的回覆 `rd1a.…` 傳回給您，其中帶有權杖。

1. **遠端使用者**啟動 `adhoc-remotedesk` 並按 **4**。程式會詢問它的 11 個 STUN 伺服器，並等待頁面的連線碼。當路由器沒有開放連接埠時，
   程式會顯示這些內容：

   ```text
    📥 Paste here the line from the page ( rd1o.… ), then Enter
    💡 On the page: 4, then Make the line - it goes into the clipboard there
   ```

2. **您**在頁面上按 **4**，然後在箭頭 ① 上按 **產生連線碼**。瀏覽器會向頁面的四個 STUN 伺服器詢問您裝置的位址。
   在圖中，每個伺服器會得到 ✓，或是變淡並出現 ✕。
3. **您**透過聊天或郵件，把頁面的連線碼 `rd1o.…` 傳給遠端使用者。頁面已經把連線碼放進剪貼簿。如果瀏覽器不讓頁面使用剪貼簿，請按
   **複製到剪貼簿**。

   接著頁面會顯示哪些 STUN 伺服器有回應、您的連線碼正在前往遠端使用者的路上，以及等待回覆的狀態：

   ![頁面上的方式 4：STUN 伺服器已回應，頁面已傳出它的連線碼，並在等待回覆](../page-4-waiting.svg)

4. **遠端使用者**把您的連線碼貼到程式的視窗中，並按 **Enter**。程式會詢問它啟動時有回應的 STUN 伺服器。然後它印出帶有權杖的回覆
   `rd1a.…`，並把回覆放進剪貼簿。

   從那時起，程式每秒向頁面的位址傳送一個短封包。因此，遠端電腦的 NAT 會為這些位址開放，並讓頁面進入。
5. **遠端使用者**用私人訊息，把剪貼簿中的回覆傳回給您。請在 15 分鐘內完成，因為程式只會等頁面這麼久。
6. **您**在同一個頁面的箭頭 ② 上貼上回覆。頁面會連線，並等待會合一分鐘。重新載入過的頁面，會忘記這個回覆屬於哪一條連線碼。
7. **頁面與程式**會合。然後頁面檢查金鑰、傳送權杖並顯示螢幕（請見[連線時](#when-you-connect)）。

   為了會合，ICE 會逐對嘗試兩條連線碼中的位址，並找出穿過兩個 NAT 的路徑。這條路徑由 DTLS 加密，並開啟一個資料通道。

程式的視窗會顯示回覆，然後顯示會合：

```text
 ✅ The answer is ready
 📨 Send this line to whoever connects:
    ╭───────────────────╮
    │  rd1a.ERBmeVBk…   │
    ╰───────────────────╯
 📋 It is in your clipboard already: just paste it into a message.

 🤝 Met the page: straight, through both routers
```

在頁面上，連線已經建立。頁面與程式直接穿過兩台路由器會合，而且遠端電腦讓您進入了：

![頁面上的方式 4：頁面與程式直接穿過兩台路由器會合，連線已建立](../page-4-alive.svg)

每一對連線碼只服務一條連線。第二位檢視者，或是連線中斷後的同一位檢視者，要在頁面上產生新的連線碼並傳送。程式執行期間會在它的視窗中讀取連線碼，
每條連線碼都有它自己的回覆和自己的會合。

網路短暫中斷不會結束工作階段，例如從 Wi-Fi 換成行動數據。程式最多等頁面 20 秒，而頁面等程式 15 秒。當程式從新的位址再次收到頁面的訊息時，
工作階段就會繼續。資料通道是為長距離連線設定的：在頁面確認之前，它可以讓更多資料在途中。

這兩條連線碼在同一個網路中也能運作，因為回覆帶有遠端電腦在那個網路中的位址。但是在那裡用方式 ① 比較簡單。使用 `--direct` 時，
程式也會一直在 `--listen` 等待方式 ① 和 ② 的連線。當它的路由器開放了連接埠時，它會印出這些連線碼。

✅ 遠端使用者要用私人訊息傳送回覆，因為回覆帶有權杖。

❌ 行動網路中的手機，無法直接與只放行自己主動要求的流量的路由器會合。手機的網路會為每個位址給手機一個新的連接埠。
路由器會丟棄來自它沒有送過資料的連接埠的封包。

❌ 兩個對稱式 NAT 也無法直接會合。

在嘗試會合之前，頁面與程式就已經知道雙方的情況：

- 頁面在產生它的連線碼時，會說明它的網路狀況。
- 程式在啟動時，會說明它的路由器狀況。從它們另一個位址回應的 STUN 伺服器，會顯示這一點。
- 您貼上回覆之後，頁面會立即告知頁面與程式不會會合。

在這些情況下，請用方式 ③。

<details>
<summary>兩條連線碼帶有什麼</summary>

| 連線碼 | 由誰產生 | 其中有什麼 | 長度 |
|:--|:--|:--|:--|
| `rd1o.…` | 頁面，當您按 **產生連線碼** 時 | STUN 伺服器所看到的您裝置的位址<br>頁面為這次會合準備的名稱和密碼<br>頁面憑證的指紋 | 約 110 個字元 |
| `rd1a.…` | 程式，當遠端使用者貼上頁面的連線碼時 | 程式的同樣內容<br>程式在自己網路中的位址，以及它有公開 IPv6 位址時的該位址<br>權杖 | 約 160 個字元 |

每個位址約增加 10 個字元。

頁面的連線碼不帶有您的裝置在它自己網路中的位址，因為瀏覽器會隱藏這個位址。每條連線碼最多含有幾個位址。
當電腦的流量經由多種路徑送出時（例如，某些網站使用 VPN），STUN 伺服器可能在多個位址看到同一台電腦。頁面與程式會嘗試每一個位址。

</details>

<details>
<summary>STUN 伺服器</summary>

並不是每個 STUN 伺服器在每個地方都連得到。Google 在中國大陸無法使用，而位於中國的伺服器在國外可能很慢或無法使用。因此，頁面與程式各自詢問多個伺服器，
並繼續使用有回應的那些：

| 地區 | 程式詢問 | 頁面詢問 |
|:--|:--|:--|
| 全世界 | Google, Cloudflare, Twilio, Nextcloud, sipgate | Google, Cloudflare |
| 中國大陸 | Xiaomi, Bilibili, Mango TV, Douyu, Tencent | Xiaomi |
| 香港 | Amazon（區域 ap-east-1） | Amazon（區域 ap-east-1） |

- 程式在啟動時會詢問它全部的 11 個伺服器，並保留有回應的那些，最近的排在最前面。每次會合時，它只再詢問這些伺服器。
  網際網路所看到的位址取決於 socket，而每次會合都有自己的 socket。
- 每次您按 **產生連線碼** 時，頁面會同時詢問它的四個伺服器，最多等它們 4 秒。頁面的伺服器比較少，是因為從五個伺服器起，
  瀏覽器會讓它的搜尋變慢。

</details>

<a id="way-4-datagrams"></a>

#### 資料包通道：指標和聲音

當工作階段使用直接連線時，頁面和程式會開啟第二條資料通道。這條通道傳送資料包。資料包是單獨的一個封包，遺失後網路不會重送。這條通道與工作階段使用同一個連線，所以不會開啟任何連接埠。

**在哪裡有效**

- 在方式 ④ 有效；在方式 ③，工作階段移到直接連線之後有效。
- 經由中繼時無效，在方式 ① 和方式 ② 也無效。在這些情況下，所有資料都走資料串流。
- 頁面的瀏覽器必須支援 WebRTC 資料通道。頁面和程式必須是同一個版本。

**它傳送什麼。** 這條通道只傳送會被後來的值取代的資料：

- 您的指標位置，從頁面到遠端電腦，
- 遠端電腦的指標位置，從遠端電腦到頁面，
- 遠端電腦的聲音，從遠端電腦到頁面，
- 您的麥克風，從頁面到遠端電腦。

其他一切都留在資料串流上：滑鼠按鍵和滾輪、按鍵、文字、觸控輸入、視訊、剪貼簿和檔案。視訊品質不變。檔案活動記錄不變。

**它有什麼幫助。** 在會遺失封包的連線上，資料串流上遺失的一個封包會延遲它後面的所有資料。在資料包通道上，遺失的封包不會延遲任何東西。指標和聲音保持最新。聲音的封包遺失時，頁面和程式會補出該封包的聲音，所以聲音不會爆音。在不遺失封包的連線上，這條通道幾乎沒有變化。

**安全**

- 這條通道在與資料串流相同的加密連線之內。通道開啟之前，直接連線會檢查雙方的金鑰。
- 程式只接受用權杖登入的檢視者傳來的資料包。
- 程式只接受控制著電腦的檢視者傳來的指標和麥克風資料包。`--deny input` 和 `--deny microphone` 對資料包的作用與對資料串流相同。
- 程式限制每位檢視者的資料包數量和大小。超出限制的資料包會被丟棄，資料串流不受影響。
- 程式會丟棄無效的資料包，工作階段繼續。

**通道未開啟時。** 工作階段一律能在資料串流上運作，通道只是一個補充。通道未開啟、已關閉，或對方不支援時，指標和聲音走資料串流。您看不到任何錯誤。

**您會看到什麼。** 頁面上畫面的統計列以 `指標和聲音：資料包` 或 `指標和聲音：資料串流` 結尾。只有工作階段使用直接連線時，這一列才會顯示它。程式的視窗在通道開啟時顯示一行，在通道關閉時顯示一行：

```text
 📡 指標和聲音現在以資料包傳送，不經資料串流：遺失的封包不會再拖住它們
 📡 資料包通道已關閉（已傳送 1200，已接收 1196，已丟棄 4）：指標和聲音重新走資料串流
```

**設定和成本。** 不需要任何設定，通道也不需要連接埠。通道會自動啟動。指標不動且沒有聲音播放時，通道不使用 CPU 和網路，也沒有計時器。指標和聲音合計每秒不到 30 KB，而且不占用資料串流的頻寬。

<a id="when-you-connect"></a>

## 連線時

每種方式都會發生同樣的步驟。圖中依序顯示：連線變成加密的、遠端電腦證明它的金鑰、頁面傳送權杖，然後螢幕出現：

![連線時：連線變成加密的，遠端電腦證明它的金鑰，頁面傳送權杖，然後螢幕出現](../connect.svg)

連線碼帶有遠端電腦金鑰的檢查碼。檢查碼是權杖和 `-` 之後的 8 個字元，這些字元是金鑰的 SHA-256 的前 40 位元。

在交握中，遠端電腦證明它的金鑰，頁面在傳送權杖之前，會把這把金鑰和檢查碼比對。如果在那個位址回應的是另一台電腦，它的金鑰就不相符，
也得不到權杖。頁面接著會顯示 `不是該連線碼所對應的電腦`，圖中也會在遠端電腦上顯示這一點。

您不必手動比對任何東西。連線碼就是證明，因為是遠端使用者把它傳給您的。

如果您手動輸入沒有檢查碼的連線碼，頁面會保留它在那個位址第一次看到的金鑰。之後，頁面會拒絕那個位址上的另一把金鑰。如果遠端電腦刻意換了新的金鑰（新的 `host.key`），
請按一次 **遺忘這台電腦的金鑰**。帶有檢查碼的連線碼不需要這個步驟，因為連線碼會告知新的金鑰。

<a id="your-computers"></a>

## 您的電腦

頁面會記住您連線過的電腦，每一台都以您給它的名稱保存，例如 **媽媽的筆記型電腦** 或 **辦公室**。清單在頁面最上方，位於四種方式的上面。
按一下名稱就能連線：頁面會使用那台電腦自己的方式和連線碼。

| 要做什麼 | 怎麼做 |
|:--|:--|
| 新增電腦 | 按連線碼欄位上的 **📷 掃描**，並把手機對準程式視窗中的 QR code。<br>頁面會問 **這是哪台電腦？**。輸入新的名稱，或按一下您已有的名稱。<br>當連線碼中的位址已在清單中時，頁面會提供那個位址的名稱 |
| 給它新的連線碼 | 連線碼在[新的權杖](#new-token)之後會改變，在方式 ③ 使用動態連接埠時，每次啟動也會改變。<br>在那台電腦上按 **📷 更新**，並再次讀取 QR code：同一個名稱會得到新的連線碼。<br>或者用 **📷 掃描** 掃描，並按一下那台電腦的名稱 |
| 查看它的連線碼 | **連線碼** 會在名稱下方顯示連線碼，再按一次就隱藏 |
| 帶到您的電腦上 | 按 **複製**，在手機上則按 **傳送**（傳給通訊軟體或郵件）。<br>在您的電腦上，把連線碼貼到那裡的頁面中 |
| 喚醒它 | **⏰ 喚醒**：由它網路中的另一台電腦（此刻已從這個頁面連線並受控制）向它傳送 Wake-on-LAN 的訊號。<br>當您連線到某台電腦時，若它告知了網路卡的資訊，這台電腦才會顯示這個按鈕 |
| 給它另一個名稱 | ✎ |
| 忘記它 | ✕ |

✅ 要喚醒一台電腦，請在兩個地方為它的網路卡開啟 Wake-on-LAN。一個是它的 BIOS 或 UEFI。另一個是 Windows 中網路卡的驅動程式：
**電源管理**（Power Management）、**允許這個裝置喚醒電腦**（Allow this device to wake the computer）。使用有線網路的電腦，比使用 Wi-Fi 的電腦更容易被喚醒。

在遠端電腦讓您進入之後，頁面也會記住您手動貼上的連線碼。頁面會以遠端電腦告知的名稱保存它，而 ✎ 可以改成您自己的名稱。方式 ④ 的回覆 `rd1a.…`
只用於一次會合。當您掃描這個回覆時，它會進入它的欄位並連線，但頁面不會保存它。

頁面最多保存 20 台電腦，最近使用的排在最前面，保存在您開啟頁面的那個瀏覽器中。另一個瀏覽器或另一個裝置有它自己的清單。

**📷 掃描** 在瀏覽器允許時，會在頁面上顯示相機畫面：

- 從手機的「下載」中開啟的頁面無法使用相機。這時 **📷 掃描** 會開啟手機的相機應用程式。您拍下 QR code 的照片，頁面會讀取照片上的 QR code。
- 在沒有相機的電腦上，**📷 掃描** 會要求提供一張圖片，例如程式視窗的螢幕截圖。

當瀏覽器有自己的 QR code 讀取器時（Android 上的 Chrome），就由它讀取 QR code。如果沒有，則由頁面自己讀取。

### 頁面的語言

頁面支援十種語言：English、简体中文、繁體中文、日本語、한국어、Deutsch、Français、Español、
Português 和 Italiano。它會採用您瀏覽器的語言。當瀏覽器的語言不是這些語言之一時，頁面使用英文。這份指南也使用
同樣的十種語言：請見最上方的語言清單。

要變更語言，請使用頁面右上角的清單。在工作階段中，請按工具列上的 ⋯：清單在 ⋯ 選單的最下方。頁面會把您的選擇保存在瀏覽器中。起始頁面會立即變更。
已經開啟的電腦，會在您下次連線到它時變更語言。

頁面不會翻譯遠端電腦傳來的內容：檔案和資料夾的名稱、電腦的名稱，以及瀏覽器的訊息。圖中程式主控台的畫面保持英文。

### 程式的語言

程式和 Android 應用程式使用與頁面相同的十種語言。程式採用系統的語言。應用程式採用手機的語言，或是您在 Android 設定中為應用程式選擇的語言。
當系統的語言不是這十種之一時，程式使用英文。

要變更程式的語言，請在第一個問題按 **6**，然後從清單中選擇一種語言。程式會把您的選擇保存在 `adhoc-remotedesk.settings` 中。
從主控台或指令碼，請使用 `--lang <code>`（請見[程式選項](#program-options)）。
[檔案活動](#file-activity)的各行在每一種語言中都保持英文，因為其他程式可以讀取它們。

<a id="in-a-session"></a>

## 工作階段中

在工作階段中，頁面的工具列覆蓋在遠端電腦螢幕的上方。若要隱藏工具列並使用整個螢幕，請拉動工具列的把手向上收起，或按一下把手。把手是工具列下方有三條線的短標籤。
再拉動或再按一次把手，工具列就會回來。頁面會記住您把工具列放在哪裡。

工具列的左邊，您會看到：

- 一個圓點：控制時為綠色，觀看時為藍色，頁面重新連線時為黃色
- 視訊線路的一個小圓點：綠色（**視訊線路：良好**）、琥珀色（**視訊線路：較慢**）或紅色（**視訊線路：不佳**）。
  把滑鼠停在它上面，就能讀到這些字
- 電腦的名稱
- 工作階段的方式：**直接連線**，或是在方式 ③ 中頁面與程式直接會合之前的**經由中繼**
- 誰在觀看，誰在控制
- 當您只能觀看時，**接管控制**

右邊是按鈕，每個按鈕都有一個圖示。把滑鼠停在按鈕上，就會顯示說明這個按鈕作用的提示：

| 按鈕 | 作用 |
|:--|:--|
| ◁ ○ □ | 僅限手機：手機的「返回」、「主畫面」和「最近使用的應用程式」按鍵 |
| ⌨ | 僅限有觸控螢幕的裝置：顯示或隱藏螢幕鍵盤。<br>觸碰螢幕不會彈出鍵盤 |
| ✏️ | 您的滑鼠或手指在遠端電腦的螢幕上繪製，而不控制它（請見[在螢幕上繪製](#drawing-over-the-screen)）。<br>繪製開啟時，➚ 繪製箭頭，圓形按鈕則變更顏色 |
| 🔊 | 在您的裝置上開啟或關閉遠端電腦的聲音。<br>連線時是關閉的 |
| 🎤 | 透過遠端電腦的喇叭播放您的麥克風。<br>連線時是關閉的 |
| ⬆ | 把檔案從您的裝置傳到遠端電腦的「下載」資料夾。<br>您也可以把檔案和資料夾拖放到螢幕上（請見[以拖放傳送檔案](#files-by-drag-and-drop)） |
| ⬇ | 由遠端使用者選擇一個檔案，頁面把它儲存到您的裝置上。<br>有接收資料夾時（見下文），頁面會把它寫到那裡 |
| 📁 | 開啟檔案面板：遠端電腦的磁碟和資料夾（請見[檔案面板](#the-file-panel)）。<br>只有控制中的檢視者看得到，而且只有在遠端使用者開啟 **Browse** 時才有 |
| **完整 / 1:1 / %** | 遠端螢幕如何符合您的視窗：整個螢幕、1:1，或是您縮放的百分比。<br>請見這個表格下方的清單 |
| ⛶ | 全螢幕。<br>**Alt+Tab**、Windows 鍵和其他系統按鍵也會傳到遠端電腦 |
| ⋯ | 三點按鈕。它會開啟您只偶爾才會變更的設定選單（見下文） |
| 紅色插頭 | 中斷連線 |

**完整 / 1:1 / %** 按鈕與檢視方式：

- **完整**：遠端電腦的螢幕符合您的視窗。
- **1:1**：遠端螢幕的一個像素就是您螢幕的一個像素，文字的大小和在遠端電腦上一樣。想用小螢幕檢視大螢幕時，請使用這種檢視方式。
  把指標或手指移到視窗的邊緣，檢視範圍就會往那個方向移動。
- **%**：您的縮放。兩指張開或合攏，就會以兩指之間的點為中心縮放檢視，就像 AnyDesk 一樣。按鈕這時會以百分比顯示縮放比例。
- 兩指一起移動，會移動已縮放或 1:1 的檢視。當整個螢幕都在檢視範圍內時，兩指移動會在遠端電腦上捲動。
- 在觸控板上，捏合手勢會像兩指一樣縮放檢視。
- 按下按鈕可以在 **完整** 和 **1:1** 之間切換。縮放之後按下它，會再次看到整個螢幕。
- 當您視窗的像素密度改變時（瀏覽器的縮放，或視窗移到另一個螢幕），1:1 檢視和 **符合視窗** 會跟著改變。
- 頁面會為下次記住「完整」和 1:1。

⋯ 選單：

| 項目 | 作用 |
|:--|:--|
| 最上方的數字 | 影格大小、每秒幀數、網路速度，以及擷取、編碼和解碼各花多少時間 |
| 顯示器清單 | 顯示遠端電腦的另一個顯示器。<br>遠端使用者正在操作的那個顯示器會有標記 |
| **符合視窗** | 遠端電腦的解析度跟隨您視窗的大小。<br>當您關閉它或離開時，解析度會恢復成原來的樣子 |
| **自動 · 60 幀/秒** | 設定遠端電腦每秒最多傳送多少幀。<br>每按一次就會變更：**30 幀/秒**，然後 **60 幀/秒**，再回到 **自動**。<br>**自動** 會跟隨您螢幕的更新率，最高 120。<br>幀數越多越流暢，但會佔用更多網路和遠端電腦的資源。<br>頁面會記住這個選擇 |
| **流量：自動** | 設定視訊最多可以佔用您網路的多少。<br>每按一次就會變更：**流量：最高 8 Mbit/s**，然後 4、2 和 1 Mbit/s，再回到 **流量：自動**。<br>在**自動**中，程式會自行跟隨您網路的速度。<br>頁面會記住這個選擇 |
| **取回所選檔案** | 取得在遠端電腦的檔案管理員（例如檔案總管）中所選的檔案。請先在那裡選取它們。<br>落點是您的指標最後一次停留在螢幕上的位置。檔案會以遠端使用者複製的檔案形式傳來：請見下方的 **儲存到此處**。<br>當那裡沒有選取任何東西時，工具列會顯示 **遠端電腦上沒有選取任何內容**。<br>只有控制中的檢視者看得到這個項目 |
| **接收拖放檔案** | 讓遠端使用者用拖放的方式把檔案傳給您。遠端電腦螢幕的右下角會顯示一個小方框。遠端使用者把視窗中的檔案拖到方框上，檔案就會傳到您的裝置。方框會保留，讓您繼續接收更多拖放，直到您再按一次這個項目：這時它會顯示 **停止接收**。<br>當程式在現場使用者的工作階段中執行時，方框才會運作。只有控制中的檢視者看得到這個項目，而且只有在遠端使用者允許檔案和剪貼簿時才有 |
| **接收資料夾：無** | 為遠端電腦傳來的檔案選擇您裝置上的一個資料夾。這個項目接著會在 **接收資料夾：** 之後顯示資料夾的名稱（請見[以拖放傳送檔案](#files-by-drag-and-drop)）。<br>**不使用接收資料夾** 會忘記這個資料夾。僅限電腦上的 Chrome 和 Edge |
| **交換 Ctrl 和 Cmd** | 僅限 Mac。Cmd 會傳送 Ctrl 給遠端電腦，而 Ctrl 會傳送 Windows 鍵。請在遠端電腦是 Windows 或 Linux 時使用，這樣 Cmd+C 就能在那裡複製。<br>頁面會記住這個選擇 |
| **鎖定指標** | 您的滑鼠可以無限制地移動遠端電腦的指標，適用於遊戲和 3D。<br>**Esc** 會釋放指標 |
| **要求管理員權限** | 在 Windows 上，會請遠端使用者確認。<br>之後您也能在以系統管理員身分執行的程式中操作 |
| **Ctrl+Alt+Del** | 傳送 Ctrl+Alt+Del：您裝置的鍵盤做不到，因為它自己的系統會攔截。<br>在 Windows 上，當程式作為服務執行時才有作用（[隨 Windows 啟動](#start-with-windows)） |
| **隱私：關 / 開** | Windows：遠端電腦的螢幕會對坐在那裡的人變黑，它本機的滑鼠和鍵盤也不會有作用。您仍然可以看到並控制它。<br>當您離開，或另一位檢視者接管控制時，它就會關閉 |
| **重新啟動電腦** | 在您確認之後，遠端電腦會重新啟動。它的程式中未儲存的工作會遺失。<br>當程式作為服務執行時，頁面最多會等 10 分鐘，然後再次連線 |

選單只提供遠端使用者允許檢視者做的事（[程式的設定](#settings-of-the-program)）。

**編解碼器。** 當遠端電腦的圖形硬體能編碼 H.265，而您的瀏覽器也能解碼時，遠端電腦就傳送 H.265 視訊。
否則它傳送 H.264。您不必選擇：程式與頁面會自行協調。當多位檢視者觀看同一個顯示器時，所有人都會得到每個人都能解碼的編解碼器。

在窄螢幕上，例如手機，工具列沒有空間放檔案按鈕和全螢幕按鈕。這些按鈕在 ⋯ 選單中也有，而電腦的名稱則在圓點的提示中。

另外：

- **鍵盤。** 套用遠端電腦的鍵盤配置，就像您的鍵盤接在遠端電腦上一樣。
- **剪貼簿。** 複製的文字和圖片可以雙向傳送。圖片以 PNG 傳送，最大 16 MB。在您的裝置上複製圖片，然後在頁面上按 **Ctrl+V**。
  圖片會進入遠端電腦的剪貼簿，並貼到那裡取得焦點的位置。瀏覽器會詢問一次是否允許讀取剪貼簿。
- **經由剪貼簿傳到遠端電腦的檔案。** 在您裝置的檔案管理員中複製檔案或資料夾，然後在頁面上按 **Ctrl+V**。它們會進入遠端電腦的剪貼簿。
  然後貼上時，會把它們放在那裡取得焦點的位置，例如檔案總管中的資料夾，或通訊軟體中的訊息。
- **經由剪貼簿從遠端電腦傳來的檔案。** 當遠端使用者在那裡複製檔案時，工具列會說明有多少個，並顯示 **儲存到此處**。有接收資料夾時，檔案會立即存到那裡。
  沒有的話，請按 **儲存到此處** 並選擇一個資料夾：檔案連同它們的資料夾會存到那裡。無法寫入資料夾的瀏覽器，則會改為逐一下載它們。已被使用的名稱會得到一個編號，和接收資料夾中一樣：儲存的檔案絕不會取代另一個檔案。
- **觸控。** 在 Windows 和使用 Wayland 的 Linux 上，最多支援十指。
- **重新連線。** 連線中斷時，頁面會重試 10 次。第一次在 0.4 秒後，接下來的間隔是 2、4、8、16 秒，然後是 30 秒。網路恢復時，頁面會立即重試。
  分頁隱藏時，頁面不會重試：您顯示分頁時它才會重試。在您要求的重新啟動之後，它每 10 秒重試一次，持續 10 分鐘。
- **隱藏的分頁。** 當頁面在背景分頁或最小化的視窗中時，遠端電腦不傳送視訊，也不為它花費任何資源。您回來時，畫面就會恢復。
- **網路速度慢。** 畫面會變粗糙，而不是延遲。當網路跟不上時，遠端電腦會降低畫質，當網路跟得上時，再把畫質提高。當單獨一位檢視者有一段時間不再確認收到畫面時，程式會丟棄等待中的畫面，並傳送新的完整畫面。
- **網路不佳。** 當視訊線路連續幾秒都不佳時，工具列在一次工作階段中會說一次 `網路似乎不佳：畫面可能會延遲。`
  旁邊的按鈕，例如 **將流量限制為 4 Mbit/s**，會把流量上限調低一級（請見 ⋯ 選單中的 **流量**）。
- **畫面凍結。** 頁面會監看您瀏覽器的視訊解碼器。當解碼器凍結或失敗時，頁面會建立一個新的。當它一再失敗時，頁面會重新連線，並在工具列告訴您。
  當 H.265 失敗時，頁面會重新連線並只要求 H.264，並在工具列告訴您。在您關閉分頁之前，它會為那台電腦保留這個選擇。
- **螢幕保持開啟。** 工作階段進行中而且您看著頁面時，您裝置的螢幕會保持開啟。頁面會向瀏覽器要求這一點，不論手機的電池設定為何。
- **Mac 鍵盤。** 用 **Cmd** 按下的按鍵，也會用 **Cmd** 放開，所以遠端電腦上不會有按鍵一直按著。

<a id="files-by-drag-and-drop"></a>

### 以拖放傳送檔案

**到遠端電腦。** 從您的檔案管理員拖曳檔案和資料夾，並放到螢幕上。資料夾會連同它所有的檔案和資料夾一起傳送，一次拖放最多 100 000 個檔案。
一次拖放的第一個檔案大小不限。之後的檔案，只有在這次拖放的檔案合計不超過 1 TiB 時才會傳送。當資料夾裡沒有檔案時，它的任何內容都不會傳送。只有控制中的檢視者可以拖放檔案，而且只有在遠端使用者允許檔案傳送時才行。

- **指標跟著您的手移動。** 拖曳時，遠端電腦的指標會隨著您的指標移動。在您的指標附近，有個標籤說明檔案會到哪裡：
  - **複製到** 加上一個名稱：指標下方的檔案總管視窗或桌面的資料夾。
  - **複製到「下載」**：遠端電腦的「下載」資料夾。
  - **複製到「下載」** 加上括號中的程式名稱，然後是 **不接受拖放**：指標下方是一個程式，檔案會到「下載」。
  - 沒有標籤：那裡什麼都不能放。
- **檔案落在哪裡。** 在 Windows 上，當您放開時，檔案會到指標下方的資料夾。在所有其他情況下，它們會到「下載」資料夾。檔案絕不會取代另一個檔案：新的檔案會得到像 `report (2).txt` 這樣的名稱。

**從遠端電腦。** 頁面以兩種方式之一，儲存遠端電腦傳來的內容：

- **有接收資料夾。** 在 ⋯ 選單中，按 **接收資料夾：無**，並選擇您裝置上的一個資料夾，只需一次。頁面會保留這個資料夾，而選單項目會顯示它的名稱。
  接著頁面會把每個檔案一塊一塊地寫入這個資料夾，不會在記憶體中保留任何副本，所以大檔案不成問題。遠端電腦的資料夾會保留它的子資料夾。
  已被使用的名稱會加上編號：`report (2).txt`。失敗或被您取消的傳輸，不會留下檔案的任何部分。
  當您再次連線時，瀏覽器可能會要求您允許寫入這個資料夾。這個項目接著會顯示 **（按下以允許）**。
  頁面會在您第一次在頁面中按下滑鼠或按鍵時詢問，或者您也可以按這個項目。
- **沒有接收資料夾。** 頁面把檔案收集在記憶體中，然後由瀏覽器下載。**儲存到此處** 每次都會詢問資料夾。

只有在您要求了檔案時，頁面才會儲存遠端電腦傳來的檔案：要求的方式是按鈕、檔案面板、貼上，或已開啟的 **接收拖放檔案**。沒有要求就到達的檔案會被捨棄。位元組數比遠端電腦所說的還多的檔案會失敗，其他檔案會繼續傳送。

頁面在儲存檔案之前，無論有沒有接收資料夾，都會清理遠端電腦傳來的每個名稱：它會移除 `\`、`:`、控制字元、會讓文字反向的字元和沒有寬度的字元，把名稱縮短到 240 個字元，
並拒絕路徑中的 `.` 和 `..`，以及深度超過 32 層資料夾的路徑。

**檔案群組。** 一次拖放、一次貼上或一個資料夾的檔案，會以一個群組傳送。它們一個接一個傳送，頁面不會等每個檔案的回覆。同一時間最多有 64 個檔案和 64 MiB
在等待回覆。遠端電腦依檔案的順序回覆。失敗的檔案只讓它自己失敗，其他檔案會繼續。

群組傳送時，工具列上的那一行會顯示 **檔案 3/12**，以及名稱和百分比。它也會顯示群組的大小和失敗檔案的數量。2 秒後，它還會顯示速度和剩餘時間。
當 10 秒內沒有任何進展時，這一行會說明這一點。結束時，這一行會說，例如 **已儲存 11 個檔案，失敗 1 個：**，並給出最先失敗的檔案的名稱和原因（最多三個）。
工具列上的 **取消** 會停止群組，並移除寫到一半的檔案。

一個傳輸進行時，不能開始另一個。這時頁面會拒絕拖放，工具列會說 **請稍候：有檔案正在傳輸。** 遠端電腦傳來的資料夾也以群組傳送。
當程式說它已送出最後一個檔案時，群組就結束了。

<a id="the-file-panel"></a>

### 檔案面板

檔案面板是頁面左側的抽屜。它像檔案管理員一樣，顯示遠端電腦的磁碟和資料夾。您在那裡開啟一個資料夾，而您拖放的檔案會剛好進入那個資料夾。
不會根據指標在螢幕上指到的東西去猜測。

📁 按鈕，或 ⋯ 選單中的 **檔案**，會開啟這個面板。只有在遠端使用者開啟了 **Browse**（請見[程式的設定](#settings-of-the-program)）、允許檔案，
而且您正在控制電腦時，才會顯示這個按鈕。按 **×** 按鈕或 **Esc** 可以關閉面板。面板會保持開啟或關閉，直到工作階段結束。在窄的頁面上，面板會佔滿整個寬度。
當面板取得焦點時，您的按鍵會傳給面板，而不是遠端電腦。按一下螢幕，按鍵就會再次傳給電腦。

- **第一層。** 面板顯示捷徑（桌面、下載、文件、圖片）和磁碟。磁碟會顯示它的標籤，以及一條顯示可用空間和總空間的長條。
- **移動。** 按一次名稱可以選取它，按兩次或按 **Enter** 可以開啟資料夾。**Backspace** 或 ↑ 按鈕會回到上一層資料夾，← 則回到上一個位置。
  清單上方的路徑是一列名稱：按其中一個就會跳到那裡。按路徑的空白處，或 **Ctrl+L**，可以輸入路徑。
  方向鍵、**Home**、**End** 和 **Page Up**、**Page Down** 可以移動選取範圍。按一個字母會跳到下一個以它開頭的名稱。**Ctrl** 和 **Shift** 可以選取多個名稱；**Ctrl+A** 選取全部。
  ⟳ 或 **F5** 會重新讀取資料夾。
- **很長的資料夾。** 面板一次要求 500 個名稱，當您捲動到最後時，再要求下一批。
- **兩種檢視。** 面板右上方的開關選擇檢視方式。**精簡檢視** 顯示圖示和名稱，欄位由上往下排，再往右排，就像檔案總管的「清單」檢視一樣。
  **表格檢視** 顯示名稱、大小和日期。頁面會記住您的選擇。
- **隱藏檔案。** 只有在 **顯示隱藏檔案** 開啟時，才會顯示隱藏檔案。一開始是關閉的。
- **連結。** 連結、junction 或其他重新分析點（reparse point）會以它自己的圖示顯示。面板絕不會開啟它，遠端電腦也絕不會跟隨它。
- **新增資料夾。** **新增資料夾** 會詢問名稱，並在已開啟的資料夾中建立這個資料夾。名稱只有一個部分：不含 `/` 或 `\`。
- **上傳。** 把檔案和資料夾拖放到清單中的一個資料夾上：檔案會進入那個資料夾。拖放到清單的空白處：它們會進入已開啟的資料夾。您手下的資料夾會有一個框，
  標籤會顯示 **複製到** 和它的名稱。**上傳檔案** 和
  **上傳資料夾** 會傳到已開啟的資料夾。資料夾會連同它所有的檔案和資料夾一起傳送，和在螢幕上一樣。第一層沒有已開啟的資料夾：請拖放到那裡的磁碟或捷徑上。
  面板會顯示每個正在傳送的檔案。傳輸結束時，會重新讀取清單。
  當遠端電腦無法把檔案收進那個資料夾時，面板會這麼說，而且不會傳送任何檔案。
- **下載。** 選取檔案和資料夾，然後按 **下載**，或是按兩次檔案。遠端電腦會一個接一個地傳送它們，而頁面會像儲存這台電腦的其他檔案一樣儲存它們（請見[以拖放傳送檔案](#files-by-drag-and-drop)）。
  第一次時，頁面會要求您選擇一個接收資料夾。遠端電腦的資料夾會連同它的子資料夾一起傳來。在檔案傳來的期間，您無法開始另一次傳輸。
  磁碟和連結無法下載。
  您也可以拖曳選取的名稱，並在頁面之外放開，例如放在您的桌面或資料夾視窗中。這和 **下載** 的作用相同。
  瀏覽器只會在按下之後不久，才能要求接收資料夾。當它沒有這樣做時，頁面會要求您按 **下載**。
- **對遠端電腦的變更。** 只有在遠端使用者開啟了 **Browse** 和 **Change**（`--allow modify`）時，這部分才有作用。
  這時會顯示第二列按鈕：**重新命名**、**刪除**、**剪下**、**複製** 和 **貼上**。它們作用於所選的名稱。
  面板一次只做一項變更，並在每項變更之後重新讀取資料夾。工具列會顯示結果，例如 **已刪除 3 個項目**，
  或 **2 個完成，1 個失敗：**，並附上第一個失敗項目的名稱和原因。磁碟、連結，以及含有取代字元的名稱，無法變更。
  - **重新命名（F2）。** 名稱會變成一個欄位，不含副檔名的名稱部分會被選取。**Enter** 接受，**Esc** 取消。
    面板會立即用遠端系統的規則檢查新名稱：沒有 `/` 或 `\`，沒有控制字元，不是 `.` 或 `..`，
    最多 255 個字元。在 Windows 上還有更多規則：不可包含 `<>:"|?*` 中的任何一個，結尾不可以是句點或空格，不可以是像 `CON` 這樣的裝置名稱。
    已經存在的名稱會被拒絕。
  - **刪除（Del）。** 面板會先詢問，並顯示數量和前幾個名稱。**取消** 取得焦點。**移至資源回收筒** 會把項目送到遠端使用者的資源回收筒，使用者可以在那裡還原。
    不會永久刪除任何東西。當資源回收筒無法收下某個項目時，它會留在原處，而面板會這麼說。手機沒有資源回收筒，所以面板會說明無法從頁面刪除檔案。
  - **剪下、複製和貼上（Ctrl+X、Ctrl+C、Ctrl+V）。** 名稱保存在頁面中，不在您裝置或遠端電腦的剪貼簿上，並且在工作階段結束時被忘記。已剪下的名稱會顯示為淡色。
    **貼上** 會把項目放進已開啟的資料夾，或是當您只選了一個資料夾時，放進您所選的資料夾。資料夾不能放進它自己。
  - **拖曳。** 把一個名稱，或所選的幾個名稱，拖到清單中的一個資料夾上，或路徑中的一個名稱上，就會把它們移到那裡。按住
    **Ctrl** 則是複製。目標會有一個框，標籤會顯示 **移到** 或 **複製到**。這不是從您裝置拖放檔案：那個動作是上傳。
  - **限制。** 面板一次最多傳送 256 個名稱。目標資料夾中已有的名稱絕不會被覆寫：那個項目會失敗，並顯示
    **已存在**。遠端電腦絕不會變更某些地方，例如磁碟的根目錄、系統資料夾，
    以及程式本身的資料夾。面板會說明這樣的項目受到保護。
- **失敗時。** 面板會用文字說明：沒有這個資料夾、遠端電腦的系統不允許、這不是資料夾、
  路徑被拒絕、遠端使用者沒有允許、遠端電腦忙碌中，或是它在 10 秒內沒有回應。
  **重試** 會再問一次。

遠端電腦無法照原樣接受的名稱，例如含有控制字元，或超過 255 個字元的名稱，會以取代字元和一條刪除線顯示。面板不會對它做任何事。

<a id="drawing-over-the-screen"></a>

### 在螢幕上繪製

要向遠端使用者指出該點哪裡或該填哪個欄位，請在遠端螢幕上繪製，不必再用說的。按工具列中的 **✏️**。
繪製開啟時，您的滑鼠或手指會繪製，而遠端電腦不會收到任何輸入。

| 您做 | 遠端使用者看到 |
| --- | --- |
| 畫一條線 | 這條線，在您畫的時候顯示在每個視窗之上 |
| 輕點或按一下 | 那個位置出現一圈擴散的漣漪，意思是「在這裡」 |
| 開啟 **➚ 箭頭**，然後畫 | 從您起筆的位置到您放開的位置的一個箭頭 |
| **●** | 變更顏色：紅、黃、綠、藍 |

每個標記會停留片刻，並在大約 2.5 秒內自行淡出。標記會讓滑鼠和觸控穿過，所以遠端使用者可以繼續在它們下面工作。
圖中顯示的標記，就是遠端使用者看到的樣子。每一位檢視者都能繪製，不只是控制中的檢視者。

要給遠端使用者一個要輸入的值，請使用剪貼簿。在您的裝置上複製這個值，然後在頁面上按 **Ctrl+V**。
然後遠端使用者把值貼到標記所指的欄位中。

| 遠端電腦 | 標記 |
| --- | --- |
| Windows、macOS | 顯示在所有東西之上 |
| 使用 X11 的 Linux | 在有合成器執行時顯示（GNOME、KDE 和大多數桌面都有） |
| 使用 Wayland 的 Linux | 不顯示：Wayland 不讓任何程式把視窗放在其他視窗之上 |
| Android | 在遠端使用者允許 **Display over other apps** 之後，顯示在其他應用程式之上。<br>應用程式有一個按鈕可以做這件事 |

### 多位檢視者

最多 8 個持有權杖的裝置可以同時連線，每個裝置顯示它所選的顯示器。所有檢視者都能看到螢幕，而其中一位控制：

![多位檢視者：所有人都能看到遠端螢幕，其中一位控制](../viewers.svg)

工具列會顯示有多少檢視者在觀看，以及誰在控制。新進入的檢視者會立即取得控制，其他人觀看。觀看中的檢視者可以用 **接管控制** 把控制權拿回來。
鍵盤、滑鼠、**符合視窗**、麥克風、剪貼簿和檔案，只有來自控制中的檢視者才會傳到遠端電腦。遠端電腦會印出誰進入、誰離開。

### 同時連線多台電腦

一個頁面可以同時連線多台遠端電腦，每台各自在一個分頁中，您可以隨意安排它們的版面：

| 您做 | 發生什麼 |
| --- | --- |
| 分頁右邊的 **+** | 表單會回來。貼上另一台電腦的連線碼，這台電腦就會在它自己的分頁中，開在其他分頁旁邊。<br>**← 返回已連線的電腦** 可以不連線就回去 |
| 把分頁拖到另一台電腦的邊緣 | 螢幕會分割：兩台電腦並排，或上下排列。<br>再拖更多分頁，它們就會像拼貼一樣鋪滿頁面。您可以移動它們之間的邊界 |
| 把分頁拖到另一個群組的分頁上 | 這個分頁會加入那個群組 |
| **▣** | 群組浮在其他群組之上，可以放在頁面的任何位置，任何大小。<br>再按一次 **▣**，就把群組放回其他群組之間 |
| **⧉** | 這台電腦在它自己的瀏覽器視窗中開啟。可以把視窗放在另一台螢幕上，或其他程式旁邊。<br>當您關閉視窗時，這台電腦會回到分頁中。<br>如果瀏覽器封鎖了視窗，瀏覽器會這麼說：請為這個頁面允許彈出式視窗 |
| 分頁上的 ✕ | 中斷那台電腦的連線 |

分頁會顯示它的電腦名稱，在連線中斷而頁面正在重新連線時，則會加上 ⟳。

只有您看得到的電腦才會傳送它們的螢幕。在另一台電腦的分頁後面，或在表單下面的電腦，不會擷取或編碼它的螢幕，它的連線也不傳送視訊。
這台電腦仍保持連線，而當您按它的分頁時，它會立即顯示它的螢幕。

<a id="android"></a>

## Android

### 手機作為遠端電腦

發行版本中的應用程式 `AdHocRemoteDesk.apk`，適用於 Android 10 或更新版本的手機或平板。它在和電腦相同的頁面上顯示手機的螢幕。

1. **在手機上**，安裝 `AdHocRemoteDesk.apk`。Android 會詢問一次是否允許來自這個來源的應用程式。
2. **在手機上**，開啟 AdHoc RemoteDesk，並像在電腦上一樣選擇四種方式之一。
3. **在手機上**，按下 **Show this screen**。
4. **在手機上**，Android 會詢問是否顯示螢幕。選擇**整個螢幕**（the entire screen，不是單一應用程式），然後按下 **Start**。
   AdHoc RemoteDesk 向 Android 要求整個螢幕。
5. **在手機上**，把連線碼傳給要連線的人。應用程式會立即把連線碼放進手機的剪貼簿，並標示為敏感內容：Android 13 及更新版本不會在剪貼簿預覽中顯示它。
   如果沒有再複製別的內容，應用程式會在 60 秒後把連線碼從剪貼簿中移除。連線碼下方的 **Share** 可以把它傳給通訊軟體。

在方式 ③ 中，手機會立即準備好讓您連線。在方式 ④ 中，它會等待頁面的回覆：請把回覆貼到應用程式中。
**Details** 會開啟應用程式對每個步驟的說明。

手機顯示螢幕期間，會有一則通知這麼說。通知中或應用程式中的 **Stop** 會停止顯示。

應用程式會像程式一樣保存它的權杖，所以連線碼中的權杖在每次啟動之間保持不變。若要讓您給出去的連線碼失效，請按 **Show this screen** 下方的
**🔑 New token: the lines given before let nobody in**。應用程式會在下次啟動時顯示新的連線碼。

這個版本中手機能做什麼：

| 項目 | 如何運作 |
| --- | --- |
| 螢幕 | 由手機的硬體編碼，大小以編碼器所能接受的為準。<br>當手機轉向時，頁面上的畫面也會跟著轉向 |
| 聲音 | 應用程式播放的聲音，只要它們允許 Android 擷取：音樂、視訊、遊戲。<br>通話則絕不會。<br>為了聲音，Android 會要求麥克風權限 |
| 您的手指和滑鼠 | 輕點、滑動、拖曳、長按、兩指。手機會即時收到它們，而不是事後才收到。<br>滑鼠左鍵是一根手指，右鍵是**返回**，中鍵是**主畫面**。<br>滾輪會捲動 |
| 手機的按鍵 | 頁面工具列中的 **◁ ○ □**：返回、主畫面、最近使用的應用程式。<br>**Esc** 也是返回 |
| 您的鍵盤 | 您輸入的內容會進入手機上取得焦點的欄位，任何語言都可以，因為頁面傳送的是字元，不是按鍵。<br>從 Android 13 起，Enter、Backspace、Delete、方向鍵、Home 和 End 在欄位中都有作用。<br>在 Android 13 之前，只有 Enter、Backspace 和 Delete 有作用（Enter 從 Android 11 起） |
| 您的麥克風 | 在頁面上按 **麥克風**，手機就會在它的喇叭上播放您的聲音。<br>應用程式會把它自己的聲音排除在傳送的聲音之外，所以您的聲音不會傳回給您 |
| 從電腦來的文字和圖片 | 在頁面上按 **Ctrl+V**，會把它們貼到手機上取得焦點的欄位中。如果手機上的應用程式接受圖片（通訊軟體就接受），圖片就能貼進去。<br>如果手機不讓您控制它，它們就在手機的剪貼簿中。點一下欄位，按住，再點 **Paste**（貼上） |
| 傳到電腦的文字和圖片 | 在頁面上按 **Ctrl+C** 或 **Ctrl+X**，會在手機上複製，複製的內容會立即傳到電腦的剪貼簿。<br>遠端使用者也可以傳送它們：<br>• 在任何應用程式中選取的文字：選取選單中的 **To the computer**<br>• 分享給 AdHoc RemoteDesk 的文字或圖片，也包括從相簿分享的<br>• 任何已複製的內容：通知中的 **Send the clipboard**<br>然後在電腦上貼上它們 |
| 從電腦來的檔案 | 它們會進入應用程式的資料夾：`Android/data/org.unirail.adhoc.remotedesk/files/Download` |
| 從手機來的檔案 | 在頁面上按 **取得檔案**。手機會顯示它的檔案選擇器，遠端使用者選擇檔案，頁面就會儲存它。<br>只有控制中的檢視者可以要求。手機在所有檢視者合計的範圍內，同一時間最多顯示 2 個選擇器 |

Android 只在應用程式位於前景時，才讓它讀取剪貼簿。因此手機不會自行傳送它的剪貼簿：只有在有人傳送時，文字才會傳出去。

要從頁面控制，以及要顯示標記，遠端使用者必須一次允許兩項權限（請見
[要在手機上允許什麼](#what-to-allow-on-the-phone)）。在那之前，手機只會顯示它的螢幕，而頁面的工具列會顯示
**✋ 手機尚未允許您控制**。遠端使用者一開啟控制，這則訊息就會消失。

當 AdHoc RemoteDesk 顯示螢幕時，手機的螢幕會保持亮著，因為手機鎖定時，Android 會停止顯示。如果手機還是鎖定了，或有人從系統列停止了顯示，手機會用通知這麼說。
接著請開啟 AdHoc RemoteDesk，再次顯示螢幕。

**Battery saving**（省電）是應用程式的一項設定：**Off**、**Auto** 或 **On**。預設是 **Auto**。省電開啟時，手機會傳送較小的畫面，每秒最多 30 幀，
而沒有變化的螢幕會在 1.5 秒之後重新傳送，而不是 0.25 秒之後。代價是螢幕開始變化時會多一點延遲。**Auto** 會在電量為
20% 或更低，或是省電模式開啟時，開啟省電，並在手機充電期間關閉它。**On** 讓省電在手機充電時也保持開啟。電量低於 10% 且沒有充電時，手機每秒最多傳送 15 幀。
應用程式會顯示這個狀態，而頁面工具列中的葉子圖示會向檢視者顯示它。當頁面被隱藏時，手機會停止編碼器，顯示畫面也不會再送資料給它。

<a id="what-to-allow-on-the-phone"></a>

### 要在手機上允許什麼

應用程式需要這些權限：

| 項目 | 用途 | 何時 |
| --- | --- | --- |
| 顯示螢幕 | 畫面。<br>在 Android 視窗中，選擇**整個螢幕**（不是單一應用程式），然後按 **Start** | 每次啟動，因為 Android 每次都會詢問 |
| 麥克風、通知 | 應用程式播放的聲音（Android 把它當作麥克風權限授予）。<br>顯示螢幕的通知 | 一次，在第一次啟動時 |
| 顯示在其他應用程式上層（**Display over other apps**） | 檢視者繪製的標記 | 一次。在應用程式中，**Marks over the screen** 旁的 **Allow** 會開啟 Android 的頁面。在那裡開啟 AdHoc RemoteDesk |
| 無障礙：**AdHoc RemoteDesk: control from the page** | 輕點、滑動、手機的按鍵、輸入 | 一次，依照下面的步驟 |
| 所有檔案存取權 | 頁面檔案面板中整個儲存空間的資料夾。只有在 **Files in the page** 開啟時才需要 | 一次。在應用程式中，**All files of the phone** 旁的 **Allow** 會開啟 Android 的頁面。在那裡開啟 AdHoc RemoteDesk |

應用程式會在 **Finish the setup, once** 下顯示還沒有允許的項目，當全部都已允許時，就會隱藏這一區。有些手機，包括 Xiaomi，會在安裝新版應用程式時關閉控制。
這時那一列會再次顯示：請像第一次一樣開啟控制。

應用程式有兩個開關，供頁面的檔案面板使用。兩者一開始都是關閉的。

| 開關 | 開啟時，檢視者可以做什麼 |
| --- | --- |
| **Files in the page** | 控制手機的檢視者可以看到手機的資料夾、從手機取走檔案，以及把檔案放進去（選項 `--allow browse`）。應用程式接著會要求**所有檔案存取權** |
| **Change files in the page** | 檢視者還可以重新命名、移動和複製檔案及資料夾（選項 `--allow modify`）。這個開關只有在 **Files in the page** 開啟時才有作用。當您關閉 **Files in the page** 時，這個開關也會關閉 |

應用程式無法在手機上刪除，因為手機沒有程式可以使用的資源回收筒，而程式只會刪除到資源回收筒。當檢視者要求刪除檔案時，手機會保留它，而頁面會說明檔案無法移到資源回收筒。

Android 只允許應用程式以無障礙服務的方式控制其他應用程式。每個手機廠商把這些服務的清單放在不同的地方。要開啟控制，遠端使用者要在手機上執行這些步驟：

1. 在 AdHoc RemoteDesk 中，按 **Control from the page** 旁的 **Turn on**。Android 會開啟**無障礙**（Accessibility）。
2. 把**無障礙**捲動到最後，找到已安裝應用程式所提供的服務清單。在 Xiaomi 手機上，這個清單是**權限**（Permissions）下的
   **Downloaded apps**：

   ![Xiaomi 手機的無障礙設定，最後是 Downloaded apps](../android/accessibility.png)

3. 點一下 **AdHoc RemoteDesk: control from the page**。開啟 **Use AdHoc RemoteDesk: control from the page**，並在開啟的視窗中允許它。這時開關就是開啟的：

   ![AdHoc RemoteDesk 控制服務，開關已開啟](../android/control-on.png)

   您不需要它下面的捷徑開關。那個開關只是在螢幕上放一個無障礙按鈕。

4. 如果開關是灰色的，而且 Android 說這項設定受到限制，請先為應用程式允許受限制的設定。從檔案安裝的應用程式，Android 需要這麼做。開啟
   **Settings → Apps → AdHoc RemoteDesk**，點右上角的 **⋮**，點 **Allow restricted settings**（允許受限制的設定），然後回到步驟 1。

如果服務清單不在步驟 2 所說的位置，請依手機廠商來找：

<details>
<summary>各手機廠商把服務清單放在哪裡</summary>

| 手機 | 無障礙中的服務清單 |
| --- | --- |
| Xiaomi、Redmi、POCO（HyperOS、MIUI） | 分頁 **General**，在最後：**Permissions → Downloaded apps** |
| Google Pixel、Motorola、Nokia：Google 製作的 Android | **Downloaded apps**（Android 12 及更早：**Installed services**） |
| Samsung（One UI） | **Installed apps** |
| OnePlus、OPPO、realme（OxygenOS、ColorOS） | **Downloaded apps** |
| vivo（OriginOS、Funtouch OS） | **Installed services** |
| Honor、Huawei（MagicOS、EMUI） | **Installed services** |

Xiaomi 的路徑是 Android 16 上 HyperOS 的路徑。其他名稱是各系統所顯示的樣子，系統的新版本可能會移動它們。

</details>

如果您還是找不到某項設定，請在**設定**（Settings）中用搜尋（最上方的放大鏡），並使用這些字詞：

| 要找什麼 | 要搜尋的字詞 |
| --- | --- |
| 服務本身 | AdHoc RemoteDesk |
| 服務清單 | Downloaded apps、Installed services、Installed apps |
| 灰色的開關 | Allow restricted settings |
| 標記 | Display over other apps |

或者按應用程式中那一列下方的 **How on this phone?**。手機的瀏覽器接著會在網路上搜尋怎麼做，搜尋字詞中帶有手機廠商和 Android 的版本。

<a id="a-phone-as-your-device"></a>

### 手機作為您的裝置

頁面在手機或平板的 Chrome 中，運作方式和在電腦上相同。請把發行版本中的 `AdHocRemoteDesk.html` 下載到手機，用 Chrome 開啟它，並貼上遠端電腦的連線碼。
接著您的手指這樣運作：

| 在您的手機上 | 在遠端電腦上 |
|:--|:--|
| 輕點、拖曳、長按 | 在 Windows 和使用 Wayland 的 Linux 上是觸控。<br>在 macOS 和使用 X11 的 Linux 上是滑鼠 |
| 輕點，然後立即在同一個位置觸碰並按住 | 在那個位置的滑鼠右鍵：輕點所選取的東西的選單 |
| 兩指一起移動 | 當檢視已縮放或在 1:1 時，它們會移動您手機上的檢視。<br>當整個螢幕都在檢視範圍內時，它們會在遠端電腦上捲動 |
| 兩指張開或合攏 | 它們縮放您手機上的檢視，而不是遠端電腦上的 |
| 檢視在 1:1 或已縮放時，一根手指在邊緣 | 檢視會往那個方向移動 |
| 輕點欄位、工具列中的 ⌨，然後輸入 | 手機的鍵盤會出現，並把文字輸入到遠端電腦游標所在的位置。再按一次 ⌨ 會隱藏鍵盤。<br>遠端螢幕會隨鍵盤往上移動並保持大小，所以您點的欄位會留在鍵盤上方。<br>觸碰螢幕不會彈出鍵盤 |
| ✏️，然後用手指 | 在遠端電腦的螢幕上繪製 |
| 工具列中的 ⌘ | 在工具列下方顯示一列手機沒有的按鍵：Ctrl、Alt、Shift、Win、Ctrl+Alt+Del、Esc、Tab、Del、方向鍵、Home、End、PgUp、PgDn、F1-F12、PrtSc |

工具列會配合窄螢幕調整。檔案和全螢幕在它的 ⋯ 選單中。工具列的把手會隱藏工具列，所以遠端螢幕會佔滿整個手機螢幕。

在這一列按鍵中，Ctrl、Alt、Shift 和 Win 會保持按下，直到下一個按鍵。點 **Ctrl**，然後在手機的鍵盤上點 **C**，遠端電腦就會收到 Ctrl+C。
再點一次已按住的按鍵可以放開它。這一列可以左右捲動，找到 F1 之後的按鍵。

<a id="options-of-the-program"></a>
<a id="program-options"></a>

## 程式選項

當您不加選項啟動程式（按兩下）時，它會在視窗中詢問需要的內容，並把您的答案保存在旁邊的 `adhoc-remotedesk.settings` 中。
加上選項時，程式不會詢問任何事，所以您可以從命令列、指令碼或服務啟動它。

| 選項 | 預設值 | 作用 |
|:--|:--|:--|
| `--listen <address:port>` | `0.0.0.0:8765` | 程式在方式 ① 和 ② 中，在哪裡等待頁面 |
| `--token <token>` | 變數 `RDP_TOKEN`，否則是 `adhoc-remotedesk.settings` 中的權杖 | 頁面必須提供的權杖。<br>如果 `adhoc-remotedesk.settings` 中沒有權杖，程式會產生一個並保存在那裡 |
| `--key <file>` | 程式旁邊的 `host.key` | 遠端電腦的金鑰。頁面以這把金鑰辨識這台電腦 |
| `--software` | | Windows：由處理器編碼視訊，即使顯示卡能編碼也一樣。這時視訊是 H.264。<br>邊長超過 4096 像素的螢幕，這時會以一半的大小傳送 |
| `--gdi` | | Windows：程式用 GDI 複製螢幕，而不是用 DXGI 的複製，並像 `--software` 一樣由處理器編碼視訊。當複製無法啟動時（沒有顯示卡的虛擬機器、遠端工作階段、沒有它的驅動程式），程式會自動這麼做。<br>GDI 比較慢：4K 或更大的螢幕，每秒的幀數會比較少。變數 `RDP_GDI=1` 的作用相同 |
| `--relay <the line of the relay>` | 連接埠 `40000` | 方式 ③：程式透過這台中繼，以 AdHoc Relay 與頁面會合。<br>請把中繼連線碼放在引號中，照路由器上的 AdHoc Relay 頁面複製出來的樣子。<br>連線碼的形式在表格下方 |
| `--relay-password <16 characters>` | 變數 `RDP_RELAY_PASSWORD` | 當 `--relay` 的連線碼中沒有中繼的密碼或金鑰時，用這個選項提供 |
| `--forward <port>` 或 `--forward <address:port>` | | 只能與 `--relay` 一起使用。<br>中繼會通往遠端電腦的這個連接埠，例如 `3389`（Windows 遠端桌面），或通往它網路中的某個 位址:連接埠。它不會通往 AdHoc RemoteDesk。<br>請見[給其他伺服器用的中繼](#relay) |
| `--direct` | | 方式 ④。<br>程式先要求路由器，為一條連線碼，把 `--listen` 的連接埠開放給這台電腦。<br>如果路由器沒有開放，程式會透過 WebRTC 與頁面會合，而您要把頁面的連線碼貼到程式的視窗中。<br>程式一直也在 `--listen` 等待方式 ① 和 ②。<br>它不能與 `--relay` 一起使用 |
| `--deny <what>` | | 檢視者不可以做的事，以逗號分隔：`input`、`clipboard`、`files`、`sound`、`microphone`、`privacy`、`restart`。<br>例如 `--deny files,restart` |
| `--allow <what>` | | 檢視者只有在您允許時才可以做的事，以逗號分隔。名稱是 `browse` 和 `modify`。<br>`browse`：控制電腦的檢視者可以列出它的磁碟和資料夾、建立資料夾、從它取走檔案或資料夾，並為它傳送的檔案選擇資料夾。它需要 `files`，所以 `--deny files` 會讓它失效。<br>`modify`：檢視者還可以重新命名、移動、複製和刪除（到資源回收筒）它所看到的內容。它需要 `browse`。<br>程式以在本機登入的使用者的權限進行這些操作。<br>例如 `--allow browse,modify` |
| `--lang <code>` | 您在選單中選擇的語言，否則是系統的語言 | 程式文字的語言：`en`、`zh-CN`、`zh-TW`、`ja`、`ko`、`de`、`fr`、`es`、`pt` 或 `it`。<br>`--lang auto` 採用系統的語言，而不是您在選單中選擇的語言。<br>選單用 **6** 做同樣的事，並保存這個選擇。檔案活動的各行保持英文 |
| `--install`、`--uninstall` | | Windows，以系統管理員身分：建立隨 Windows 啟動程式的服務，或移除它。服務採用程式旁邊 `adhoc-remotedesk.settings` 的設定。選單用 **5**，再按 **8** 也能做到同樣的事（[隨 Windows 啟動](#start-with-windows)） |

`--relay` 的連線碼：

- 第一個 👉 之前是中繼的密碼，或固定連接埠或使用者的金鑰。
- `:` 之後是中繼的請求連接埠，當它不是 40000 時。
- 結尾的 👉 可以省略。
- 如果中繼的位址會改變，連線碼中會以 🌐 取代第一個 👉，而程式會讀取中繼的位址：
  - 兩個 🌐 之間的每個部分是一個讀取金鑰、👉、程式讀取位址的中繼、`:`，以及那台中繼的連接埠。
  - 最後一個 🌐 之後是您所連線的那台中繼的請求連接埠。
- 您可以把 👉 輸入成 `>`，把 🌐 輸入成 `@`。

範例：

```text
adhoc-remotedesk --token MySecretToken2026          a token of your own, not the kept one
adhoc-remotedesk --listen 192.168.1.20:9000         only in the local network, on port 9000
adhoc-remotedesk --relay 'Tr7kQ2xZp4Lm9sWd👉router.example.org:20000👉'                      a relay whose port of requests is 20000
adhoc-remotedesk --relay 'Fx2pL8wNq7Rk3mZa👉router.example.org:40000👉'                      the key of a fixed port of it: the same line at every start
adhoc-remotedesk --relay 'Tr7kQ2xZp4Lm9sWd🌐Rk8mP2qLx3Vb7NtY👉198.51.100.9:40000🌐40000👉'  its address changes: read at 198.51.100.9
```

<a id="safety"></a>

## 安全性

**權杖**

- 只有持有權杖的人才能進入。
- 同一個位址連續 5 次錯誤的權杖之後，遠端電腦會有一分鐘不讓這個位址進入。正確的權杖會清除這個位址的計數。一個位址的計數，在 10 分鐘內沒有錯誤權杖後，會重新開始。IPv6 位址依它的前 64 位元（它的 /64 網路）計數，因為一台電腦可以使用該網路中的任何位址。
- 透過 WebRTC 與程式會合的頁面（使用兩條連線碼的方式 ④，以及工作階段移到直接連線之後的方式 ③），來自程式自己的位址，所以共用一個計數。一個位址的連線數上限不適用於它們。
- 所有位址合計在最近一分鐘內的錯誤權杖有 200 個或更多時，遠端電腦不讓任何人進入。
- 程式同一時間最多接受 64 條連線，其中同一個位址最多 16 條，同一個位址 10 秒內最多 40 條新連線。45 秒後仍未登入的連線會被關閉。
- 程式在首次啟動時產生權杖並保存下來，所以連線碼不會改變。`--token` 可以指定另一個權杖。
- 程式旁邊的 `adhoc-remotedesk.settings` 以純文字保存權杖。在 Linux 和 macOS 上，程式建立這個檔案和金鑰檔案時，只讓它們的擁有者可以讀取。在 Windows 上使用服務時，只有系統和管理員可以讀取它們。其他情況下，任何能讀取程式資料夾的人，都能讀到權杖。
- 要讓先前給出的所有連線碼失效，請按 **5**，再按 **9**（[新的權杖](#new-token)）。
- 含有權杖的連線碼會經過剪貼簿。剪貼簿歷程記錄（在 Windows 上是 **Win+V**），或是在裝置之間共用的剪貼簿，會保留它們。手機應用程式會把連線碼標示為敏感內容，並在 60 秒後移除。
- 頁面把[您的電腦](#your-computers)連同它們的連線碼和權杖，保存在它的瀏覽器中。任何使用那個瀏覽器的人，只要那裡的程式以同一個權杖執行，
  就能連線到它們。
- 清單中電腦旁的 ✕ 會讓頁面忘記它。

**金鑰**

- 頁面會檢查遠端電腦的金鑰。
- 如果頁面所知道的位址上，是另一把金鑰回應，頁面會拒絕它，因為那裡回應的可能是別人。

**加密**

- 您的裝置與遠端電腦之間的一切，都以 [Noise](https://noiseprotocol.org/) 加密。
- 途中的路由器和中繼傳遞資料，但讀不到它。

**中繼**

- 程式旁邊的 `adhoc-remotedesk.settings` 以純文字保存中繼的密碼，中繼位址則另外保存。
- 這個檔案有上面為權杖說明的保護：任何能讀取它的人，都能讀到那個密碼。
- 中繼的密碼或金鑰絕不會在網路上傳送。程式以密碼或金鑰的 ID 來指稱它，並用它簽章。
- 程式只接受由金鑰簽章的回覆。
- 中繼只把會合連接埠交給程式的 ID：8 個隨機位元組，每次啟動都是新的。
- 中繼只把固定連接埠交給它的金鑰。
- 只有程式送出要求的那個位址，才能開啟會合連接埠。
- 任何到達會合連接埠的人，仍然需要權杖。
- 使用 `--forward` 時，中繼會直接通往指定的伺服器。任何撥打會合連接埠的人，都會到達那個伺服器，而不需要 AdHoc RemoteDesk 的權杖。
- 那個伺服器自己的登入，就成了它唯一的保護。請見[給其他伺服器用的中繼](#relay)。

> [!WARNING]
> 請為 `--forward` 後面的伺服器設定難以猜到的登入方式，因為會有人試著猜它。對 Windows 遠端桌面，請使用專屬的長密碼，
> 16 個字元或更多。

**方式 ④**

- 使用一條連線碼時，路由器會在程式執行期間，把程式的連接埠對網際網路開放，就像方式 ② 一樣。
- 這時只有持有權杖的人才能進入，而程式停止時，連接埠就會關閉。
- 使用兩條連線碼時，程式的回覆帶有權杖，而回覆只會交給傳送連線碼的那個人。
- STUN 伺服器只會得知雙方的位址，不會知道其他任何事。
- 資料直接在雙方之間傳送，並經過兩次加密：DTLS，以及它裡面的 Noise。

**手機**

- 應用程式只有在顯示它的螢幕期間，才控制手機，而且只對持有權杖的檢視者。
- 應用程式的無障礙服務不會做其他任何事。
- 遠端使用者隨時可以在手機設定中關閉這項服務。
- 應用程式把含有權杖的連線碼標示為敏感內容後放進剪貼簿，並在 60 秒後（如果它還在那裡）把它移除。
- 只有應用程式自己才能讓手機把它的剪貼簿傳給電腦，其他應用程式不能。
- 應用程式會把它自己的聲音排除在傳送的聲音之外，所以頁面的麥克風不會傳回頁面。

**遠端使用者決定什麼**

- 遠端使用者選擇檢視者可以做什麼（[程式的設定](#settings-of-the-program)）。無論頁面要求什麼，程式都會拒絕已關閉的項目。
- 當開啟隱私的檢視者離開，或不再控制時，隱私會自動關閉。
- 在遠端使用者允許之前，檔案面板是關閉的（`--allow browse`，或設定中的 **0**）。之後，控制電腦的檢視者，可以在本機登入的使用者能讀寫的任何地方讀寫，
  其他地方則不行。使用服務時，程式以在本機登入的使用者身分運作。沒有人登入時，面板會拒絕。
- 面板會顯示連結（符號連結、junction 或其他重新分析點），但絕不會進入它。程式會拒絕穿過連結的路徑。
- 在遠端使用者也允許之前，變更檔案是關閉的（`--allow modify`，或設定中的 **m**）。程式不會覆寫檔案：已經存在的名稱會讓那個項目失敗。
  它不會變更磁碟的根目錄、系統資料夾、程式的資料夾，以及它的金鑰和設定檔。刪除會把項目移到資源回收筒，絕不會永久刪除。
  當資源回收筒無法收下項目時，項目會留在原處。
- 程式會把面板的每次使用，在它的視窗中寫成一行帶有時間的記錄：誰列出了什麼、誰取走了什麼、誰選擇了資料夾、誰變更了什麼，
  以及每次拒絕（[File activity](#file-activity)）。

**Windows 的服務**

- 服務以系統身分執行程式，所以檢視者可以到達登入畫面和 Windows 的提示視窗（UAC）。任何持有連線碼及其權杖的人，隨時都能進入，
  遠端電腦前即使沒有人也一樣。請保密連線碼。
- 服務在它的資料夾中保存一份 `adhoc-remotedesk.settings` 的副本。要變更權杖，請按 **5**，再按 **9**，並用 **8** 把服務關閉再開啟。
  遠端使用者接著會把新的連線碼傳給您。
- 服務在它的資料夾中保存 `host.key`、`adhoc-remotedesk.settings` 和連線碼檔案，只有系統和管理員可以讀取。電腦的其他使用者讀不到它們。
- **要求管理員權限** 會以管理員身分重新啟動程式。程式把權杖和中繼密碼透過暫存檔交給新的處理序，而不是放在命令列上，因為電腦上的其他程式可以讀到命令列。新的處理序讀取該檔案後會把它刪除。
- **Ctrl+Alt+Del** 使用 Windows 的函式庫 `sas.dll`。程式只從 `System32` 資料夾載入它。
- 服務不顯示視窗：遠端使用者看不到誰連線的訊息，也看不到檔案活動的記錄。它的記錄檔是 `C:\Program Files\AdHoc RemoteDesk` 中的
  `adhoc-remotedesk-service.log`。
- 從頁面貼上的檔案會到 `C:\ProgramData\AdHoc RemoteDesk\pasted`，電腦的每位使用者都能讀取它們。程式會在那裡保留最後兩次貼上的內容，並移除較舊的。

<a id="when-something-goes-wrong"></a>

## 出問題時

如果程式在 Windows 上當機，它的視窗會顯示出了什麼問題，並保持開啟，直到您按 **Enter**。程式也會把報告寫到程式旁邊的 `adhoc-remotedesk-crash.log`，
如果無法寫在自己旁邊，則寫到 `%TEMP%`。報告會顯示：

- 什麼失敗了，
- 在哪個函式庫中失敗，
- 導致失敗的呼叫。

如果那個函式庫不在程式的資料夾中，它屬於 Windows 或其他程式，例如 VPN 或防毒軟體。如果它不屬於 Windows，請關閉那個其他程式，再重新啟動 AdHoc RemoteDesk。
如果視窗說這個函式庫是 Winsock 的分層提供者（LSP），關閉其他程式沒有用。請依照視窗給的步驟操作。
回報當機時，請附上記錄檔。

下面的表格列出您在頁面上、程式的視窗中和手機上可能看到的內容。頁面會把它的訊息顯示在圖片下方、它各部分的旁邊，或它的工具列中。

**任何方式**

| 頁面顯示 | 原因 | 該怎麼做 |
|:--|:--|:--|
| `電腦沒有回應。` | 這個位址連不到遠端電腦，或程式沒有在那裡執行 | 檢查位址和連接埠。<br>從另一個網路連線時，請用方式 ②、③ 或 ④ |
| `遭拒絕：權杖錯誤。` | 權杖不相符 | 再複製一次權杖。<br>方式 ③ 請再複製一次完整的連線碼 |
| `遭拒絕：錯誤的權杖過多` | 您的位址連續 5 次錯誤的權杖，或所有位址合計有非常多錯誤的權杖 | 等一分鐘 |
| `遭拒絕：電腦的檢視者人數已滿。` | 已經連線了 8 位檢視者 | 等到有檢視者離開 |
| `這台電腦回傳了另一把金鑰` | 遠端電腦有新的金鑰檔，或是在那個位址回應的是另一台電腦 | 如果金鑰是刻意更換的，請按 **遺忘這台電腦的金鑰** |
| `這不是遠端電腦的連線碼：…` | 您在箭頭上的欄位中貼了別的東西 | 貼上程式印出的完整連線碼，例如 `192.168.1.20:8765/K7QM2XHP9RTA4WZD8CNE-24NDRCK9` |
| `缺少權杖：…` | 欄位中只有位址，沒有 `/` 和權杖 | 貼上程式印出的完整連線碼 |

**方式 ③**

| 您看到的 | 原因 | 該怎麼做 |
|:--|:--|:--|
| 頁面進不去，而程式在等待 | 連線碼來自程式較早的一次啟動。<br>或者遠端電腦睡眠了一分鐘或更久，中繼不再保留它的連接埠 | 遠端使用者再次啟動程式，並傳送新的連線碼。<br>遠端使用者關閉睡眠 |
| 程式顯示 `AdHoc Relay: no port of meeting from …` | 密碼或金鑰錯誤。<br>或請求連接埠錯誤（固定連接埠的連線碼中帶有它自己的連接埠）。<br>或中繼在金鑰錯誤之後，封鎖了遠端電腦的位址 | 請從路由器上的 AdHoc Relay 頁面再複製一次中繼連線碼，因為它的密碼或連接埠可能會改變。<br>請見 [AdHoc Relay](https://github.com/AdHoc-Protocol/AdHocRelay#when-something-goes-wrong) |
| 快速重新連線幾次之後無法連線 | AdHoc Relay 在同一位址和連接埠發出 5 次短於 20 秒的連線之後，會封鎖該位址 10 分鐘。連續幾次快速重新連線可能會達到這個限制 | 請等待 10 分鐘。<br>或使用其他方式 |

**方式 ④，在頁面上**

| 頁面顯示 | 原因 | 該怎麼做 |
|:--|:--|:--|
| `直接連線：本裝置與遠端電腦無法直接連線` | 您裝置的網路會為每個位址給它一個新的連接埠，行動網路就是這樣。遠端電腦的路由器只放行它自己要求的流量。<br>頁面在產生連線碼時發現這一點，而程式在它啟動時，也就是會合之前發現 | 請用方式 ③。<br>或讓您的裝置連到 Wi-Fi。<br>或在遠端電腦的路由器上，為它轉送一個連接埠 |
| `直接連線：遠端電腦沒有回應任何檢測` | 遠端電腦的路由器，或遠端電腦上的防火牆，不放行遠端電腦沒有要求的任何東西。<br>在這則訊息上方，記錄會顯示遠端電腦的每個位址、送到那裡的檢測，以及有回應的檢測 | 請用方式 ③。<br>或在遠端電腦的路由器上，為它轉送一個連接埠 |
| `直接連線：遠端電腦的檢測已送達，但它的回應一個也沒有送達` | 您的裝置與遠端電腦之間有某個東西，只放行單一方向的流量 | 請用方式 ③ |
| `直接連線：位址已連通，但加密通道沒有開啟` | 程式放棄了這次會合，因為它被停止了、已過了 15 分鐘，或是回覆屬於較早的連線碼 | 按 **產生連線碼**，並傳送新的連線碼 |
| `這是對先前產生之連線碼的回覆：…` | 收到了回覆（`rd1a.…`），但這個頁面並沒有產生連線碼，因為有人在它產生連線碼之後重新載入了頁面 | 按 **產生連線碼**，並傳送新的連線碼 |
| `直接連線已中斷：請重新產生連線碼。` | 方式 ④ 的連線中斷了 | 按 **產生連線碼**，並傳送新的連線碼 |
| 頁面的統計列以 `指標和聲音：資料串流` 結尾 | 資料包通道沒有開啟。瀏覽器不支援 WebRTC 資料通道，或頁面和程式不是同一個版本 | 使用支援 WebRTC 資料通道的瀏覽器。<br>使用程式提供的頁面。<br>不會遺失任何東西：工作階段在資料串流上運作 |

**方式 ④，在程式的視窗中**

| 您看到的 | 原因 | 該怎麼做 |
|:--|:--|:--|
| 程式顯示 `Not a line of the page` | 程式的視窗中貼了別的東西 | 貼上頁面的完整連線碼，`rd1o.…` |
| 程式在啟動時顯示 `None of the 11 public STUN servers answers`，或在會合時顯示 `No public STUN server answered` | 遠端電腦連不到任何 STUN 伺服器。它沒有網際網路，或防火牆封鎖了 UDP | 這時只有同一個網路中的頁面，才能與遠端電腦會合。<br>請用方式 ① 或 ③ |
| 程式不顯示它自己的連線碼，而是立即要求頁面的連線碼 | 路由器不支援 UPnP、NAT-PMP 或 PCP，或是把它們關閉了。<br>或者路由器位於網路業者的 NAT（CGNAT）之後，或位於另一台路由器之後 | 請用[兩條連線碼](#way-4-two)。<br>或在路由器的設定中開啟 UPnP。<br>或用方式 ③ |
| 程式顯示 `The router gave another port` | 路由器重新啟動，並給了新的連接埠 | 傳送程式顯示的新連線碼 |
| 網際網路的連線碼無法從同一個網路連線 | 路由器不會把送往它自己位址的連線傳回網路 | 在那個網路中，請在頁面上按 **1**。<br>貼上網際網路的連線碼，並改成遠端電腦在那個網路中的位址和連接埠 8765：請見[一條連線碼](#way-4-one) |
| 程式在啟動時顯示 `The router of this computer is strict` | 路由器的 NAT 會為每個伺服器給不同的連接埠 | 在家裡或辦公室的頁面可以與遠端電腦會合。<br>行動網路中的手機需要方式 ③ |
| 程式在啟動時顯示 `The router of this computer lets in only what it asked for` | 路由器會丟棄來自遠端電腦沒有送過資料的位址和連接埠的流量。STUN 伺服器依程式的要求，從它們的另一個位址回應，結果什麼都沒有進來 | 與上一列相同。<br>在家裡或辦公室的頁面可以與遠端電腦會合。<br>行動網路中的手機需要方式 ③ |
| 程式顯示 `This page will not meet this computer directly` | 路由器和上面兩列的情況相同，而且頁面的網路會為每個位址給它一個新的連接埠 | 請用方式 ③，或讓頁面使用 Wi-Fi |

**頁面**

| 您看到的 | 原因 | 該怎麼做 |
|:--|:--|:--|
| 從 `https://` 網站開啟的頁面無法連線 | 這樣的頁面只能連到 `wss://`，但程式使用的是 `ws://`（它自己會加密） | 從磁碟或從 `http://` 網站開啟頁面 |
| 登入失敗，頁面顯示連線已關閉 | 頁面和程式來自不同的版本，它們不能一起運作 | 請使用程式提供的頁面，因為程式自己提供頁面。<br>儲存下來的頁面檔案副本必須與程式來自同一個版本 |
| 大型顯示器上的幀率很低 | 遠端電腦的顯示卡沒有視訊編碼器 | 開啟 **符合視窗**，並把您的視窗縮小 |

**手機**

| 您看到的 | 原因 | 該怎麼做 |
|:--|:--|:--|
| `✋ 手機尚未允許您控制` | 手機的無障礙設定中，控制是關閉的。<br>有些手機，包括 Xiaomi，會在安裝新版應用程式時把它關閉 | 遠端使用者要把它開啟，請見[要在手機上允許什麼](#what-to-allow-on-the-phone) |
| 控制開關是灰色的 | Android 會限制從檔案安裝的應用程式 | **Settings → Apps → AdHoc RemoteDesk → ⋮ → Allow restricted settings**，然後開啟開關 |
| 頁面不再顯示手機的螢幕 | 手機鎖定了，或有人從系統列停止了顯示。應用程式的通知會這麼說 | 在手機上開啟 AdHoc RemoteDesk，再次按 **Show this screen** |
| 標記沒有顯示 | AdHoc RemoteDesk 的 **Display over other apps** 是關閉的 | 在應用程式中，按 **Marks over the screen** 旁的 **Allow** |
| 貼上的圖片沒有出現 | 位於前景的應用程式，在那個欄位中不接受圖片 | 把圖片貼到接受圖片的應用程式中，例如通訊軟體或記事 |
| 頁面上某個應用程式的畫面是黑的 | 該應用程式對擷取隱藏了它的畫面，例如銀行、付款或密碼應用程式 | 沒有任何辦法，因為 Android 不讓任何程式看到那個畫面 |

<a id="limits"></a>

## 限制

**電腦**

- 沒有服務時，程式無法到達登入畫面、Ctrl+Alt+Del 或 Windows 的確認視窗（UAC），因為它在遠端使用者的工作階段中執行。有了服務（[隨 Windows 啟動](#start-with-windows)），就可以。
- 服務只有 Windows 才有。在 Linux 和 macOS 上，程式不會隨系統自動啟動。
- 隱私只適用於 Windows 10 2004 版及更新版本。
- 程式執行時，會自行防止電腦進入睡眠。手動要求的睡眠，或闔上螢幕，它無法阻止：睡眠中的電腦不會讓任何人進入，但 Wake-on-LAN 可以喚醒它。
- 在 Linux 上，當驅動程式提供 VA-API 時，由顯示卡編碼視訊。沒有 VA-API 時，由處理器編碼，所以大型顯示器每秒的幀數會比較少。
  當顯示卡沒有視訊編碼器時，Windows 也是如此。
- 在 Windows 上，程式執行期間會關閉它的主控台的 QuickEdit 模式，程式結束時再把它開啟。所以在視窗中用滑鼠按一下或選取，不會使程式停止。
- 在使用 Wayland 的 Linux 上，**符合視窗** 沒有作用，標記也不會顯示。
- 在使用 X11 的 Linux 和 macOS 上，觸控的作用就像滑鼠。
- 您的麥克風透過遠端電腦的喇叭播放，所以遠端電腦上的程式不會把它當作麥克風聽到。
- 在 Linux 上，在遠端電腦上複製的圖片會在一秒內到達頁面，因為程式是每隔一段時間檢查剪貼簿。

**檔案面板：變更**

- 一次要求最多變更 256 個項目。每位檢視者一次只能有一項變更，而執行超過 10 分鐘的變更會被停止。
- 變更絕不會覆寫。移動或複製到已有該名稱的資料夾時，那個項目會失敗。
- 資料夾不能放進它自己。連結、junction 和其他重新分析點不會被跟隨：複製裡面有這類項目的資料夾會失敗，程式會移除已經複製的內容。
- 從一個磁碟移到另一個磁碟，是複製、檢查數量和位元組，然後把來源刪除到資源回收筒。
  當資源回收筒拒絕時，程式會移除複本，來源保持不動。
- 在 Windows 上，刪除使用項目所在磁碟的資源回收筒。項目必須在固定磁碟上，它的路徑必須短於 259 個字元（面板的其他動作可以用最長 4096 個字元的路徑，請見下文），資源回收筒必須是開啟的，
  而且項目必須放得進資源回收筒。呼叫之後，程式會檢查項目已經消失，而且資源回收筒有它的記錄。當有一項檢查失敗時，回應就是失敗，而程式絕不會永久刪除。
  當程式作為 Windows 的服務執行時，這項檢查可能無法運作，因為 Windows 的 shell 不支援服務。
- 在 Linux、macOS 和 Android 上，不可覆寫的移動會先檢查名稱再移動，所以在那一瞬間由另一個程式建立的檔案，可能會被覆寫。
- 手機沒有資源回收筒，所以刪除在手機上無法使用。

**手機**

- 手機需要 Android 10 或更新版本。Android 每次啟動都會要求顯示螢幕的權限，而且在手機鎖定時會停止顯示。
- 鎖定畫面，以及對無障礙隱藏的系統畫面，不接受輸入。隱藏自己畫面的應用程式會顯示為黑色。
- 手機沒有可以懸停的指標，所以滑鼠只有在按鍵按下時才會移動。鍵盤輸入的是文字，不是按鍵。
- 作為遠端電腦的手機，檔案無法經由剪貼簿傳送：Android 在那裡沒有檔案清單。請使用檔案按鈕。

**所有地方**

- 播放東西時，聲音約佔 128 kbit/s，麥克風約 32 kbit/s。靜音時不會傳送。
- 剪貼簿可以傳送文字、圖片（PNG，最大 16 MB）和檔案。
- Wake-on-LAN 需要同一網路中另一台執行著程式的電腦，以及為要喚醒的電腦的網路卡開啟 Wake-on-LAN。
- 接收資料夾，以及搭配資料夾的 **儲存到此處**，只能在電腦上的 Chrome 和 Edge 中使用。在其他地方，檔案會以下載的方式，一個一個傳來。
- 指標附近的標籤，以及拖放到它下方資料夾的功能，需要執行 Windows 的遠端電腦。

**檔案面板：清單、名稱與傳輸**

- 清單的每個回應最多有 500 個項目，名稱很長時更少：一個回應中的名稱最多約 128 KiB。檢視者會要求下一部分，直到回應說沒有更多為止。
- 超過 50 000 個項目的資料夾不會被列出。耗時超過 5 秒的列出會停止。
- 一位檢視者可以在面板中同時有 4 個清單要求，所有檢視者合計最多 32 個。程式會以忙碌的回應來回答其他的要求，而面板會說 **電腦忙碌中。請稍後重試。**
- 路徑最多 4096 個字元，最多 64 個部分。名稱最多 255 個字元。路徑的各部分之間是 `/`。
  在 Windows 上，它以磁碟機代號開頭，例如 `C:/`。含有 `<>:"|?*` 的名稱、以句點或空格結尾的名稱，以及裝置名稱（例如 `CON` 或 `NUL`），對面板來說都不是檔案名稱。
- 含有控制字元或方向標記的名稱，以及超過 255 個字元的名稱，會以符號 � 取代每個這樣的字元來顯示。面板無法開啟那個檔案或資料夾。
- 從面板取走的資料夾，以及從遠端電腦貼上來的檔案，最多 100 000 個檔案，位元組數沒有限制：您裝置的磁碟滿了會告訴您。檔案更多的資料夾會被拒絕，檔案更多的貼上只會傳送前 100 000 個。面板不會取走整個磁碟。一個檔案群組在一次傳輸中傳送，而第二次傳輸要等第一次結束才能開始。
- 新資料夾是用沒有被使用的名稱建立的。如果名稱已被使用，面板會這麼說，並且什麼都不建立。
- 面板從磁碟和捷徑（桌面、下載、文件、圖片）開始，這些是在本機登入的使用者的。

**各種方式**

- 方式 ② 在行動數據上很少能運作，因為電信業者不會給手機公開位址。
- 方式 ③ 和 AdHoc Relay 一樣，只能用 IPv4。遠端電腦不可以睡眠（請見[經由 AdHoc Relay](#way-3)）。使用動態連接埠時，
  連線碼在程式每次啟動時都會改變：只有固定連接埠能讓它在重新啟動後保持不變。
- 使用一條連線碼的方式 ④，只能在 `--listen` 的連接埠上用 IPv4 和 TCP。如果程式透過 UPnP 要求路由器，路由器可能在外部給另一個連接埠，
  而連線碼會顯示那個連接埠。
- 使用兩條連線碼的方式 ④，每位檢視者以及每次中斷之後，都需要一對新的連線碼。它沒有中繼（TURN），所以下列情況需要方式 ③：
  - 兩個對稱式 NAT，
  - 行動網路中的手機，加上只放行自己所要求流量的路由器。

<a id="building"></a>

## 建置

GitHub 會建置一切。每次執行 [`build.yml`](../../.github/workflows/build.yml) 會產生：

- Windows、Linux 和 macOS 的程式，每個旁邊都有它的加密函式庫，
- 每個 Windows 程式的安裝程式，以及適用於 Debian 和 Ubuntu 的 `.deb` 套件，
- `THIRD_PARTY_NOTICES.md` 和 `SHA256SUMS.txt`（發行版本每個檔案的 SHA-256），
- Android 應用程式（`android/`），以程式作為它的函式庫，適用於 ABI arm64-v8a、armeabi-v7a 和 x86_64，
- 頁面。

當推送到 `main` 並通過所有建置時，這個工作流程會把結果發布為 `host/Cargo.toml` 中那個版本（`v1.0.0`）的發行版本。新的版本會有自己的發行版本。
當同一個版本再次建置時，新的檔案會取代它的發行版本中的檔案。

在本機建置：

```text
cd host
cargo build --release --locked     the program: host/target/release/adhoc-remotedesk

cd viewer
npm ci
npm run build                      the page: viewer/AdHocRemoteDesk.html, one file; viewer.html with viewer.js beside it
npm run pictures                   the pictures of this README: docs/*.svg
```

`--locked` 和 `npm ci` 依 `host/Cargo.lock` 和 `viewer/package-lock.json` 中的版本建置，鎖定檔與清單不一致時會失敗。要使用更新的版本，請在 `host` 中執行 `cargo update`，或在 `viewer` 中執行 `npm update`。然後在儲存庫根目錄執行 `node packaging/notices.mjs`，重新產生 `THIRD_PARTY_NOTICES.md` 和 `third-party/`。

建置程式時，也會把加密函式庫放在程式旁邊。建置會從 `host/adhoc-crypto.lock` 所信任的發行版本取得這個檔案，並檢查它的 SHA-256。雜湊與清單中的不同時，建置會停止並刪除該檔案。要信任 adhoc-crypto 的更新發行版本，請檢查它的提交和檔案，把它的雜湊和提交寫進 `host/adhoc-crypto.lock`（該檔案開頭說明了方法），並在每個系統上測試建置。三個環境變數可以改變這一點：

| 變數 | 作用 |
|:--|:--|
| `ADHOC_CRYPTO=off` | 建置不取得任何函式庫：請把您自己的函式庫放在程式旁邊 |
| `ADHOC_CRYPTO_URL` | 建置從這個位址取得函式庫，例如您自己建置的函式庫。除非 `ADHOC_CRYPTO_SHA256` 給出雜湊，否則不檢查該檔案 |
| `ADHOC_CRYPTO_SHA256` | 檔案必須具有的 64 位十六進位雜湊，取代 `host/adhoc-crypto.lock` 中的雜湊 |

在 Linux 上，建置程式之前請先安裝這些函式庫：

```text
sudo apt-get install pkg-config clang libclang-dev libpipewire-0.3-dev libspa-0.2-dev libpulse-dev nasm
```

<details>
<summary>Android 應用程式及其簽章</summary>

要建置 Android 應用程式，您需要 [Android NDK](https://developer.android.com/ndk) 和
[cargo-ndk](https://github.com/bbqsrc/cargo-ndk)。加密函式庫來自它自己的發行版本，並以應用程式載入的名稱，放在程式旁邊。指令碼 `packaging/adhoc-crypto.sh` 從 `host/adhoc-crypto.lock` 所信任的發行版本取得該檔案，並檢查它的 SHA-256：

```text
cd host
cargo ndk -t arm64-v8a --platform 29 rustc --lib --release --crate-type cdylib
cp target/aarch64-linux-android/release/libadhoc_remotedesk.so ../android/src/main/jniLibs/arm64-v8a/
sh ../packaging/adhoc-crypto.sh fetch adhoc-crypto-android-arm64.so ../android/src/main/jniLibs/arm64-v8a/libadhoc-crypto-0.1.so

cd android
gradle assembleRelease             the app: android/build/outputs/apk/release/
```

工作流程會用儲存庫機密中的金鑰，為發行版本的 APK 簽章：`ANDROID_KEYSTORE`、`ANDROID_KEYSTORE_PASSWORD`
和 `ANDROID_KEY_ALIAS`。因此，新的版本可以直接安裝在前一個版本之上。沒有這些機密時，則由偵錯金鑰為 APK 簽章。

</details>

在您變更按鍵表（`keymap/dom_code_data.inc`）之後，請執行 `node keymap/gen.mjs`。

<details>
<summary>資料夾和檔案</summary>

- [`RemoteDesk.cs`](../../RemoteDesk.cs)：程式和頁面使用的通訊協定的描述。
- [`host/`](../../host)：程式，使用 Rust。
  - `src/relay.rs`：方式 ③、中繼連線碼，以及程式在會合之後如何處理連線。會合本身在 AdHoc 執行階段的
    `protocol/lib/network/TCP/relay.rs` 中。
  - `src/portmap.rs`：方式 ④，路由器的連接埠，透過 UPnP、NAT-PMP 和 PCP。
  - `src/direct.rs`：方式 ④，由 [str0m](https://github.com/algesten/str0m) 提供的 WebRTC。
- [`viewer/`](../../viewer)：頁面，使用 TypeScript。
  - `src/direct.ts`：方式 ④。
  - `src/scene.ts`：頁面的圖片，使用 [Rough.js](https://roughjs.com) 製作的手繪風格，文字使用
    [Coming Soon](https://fonts.google.com/specimen/Coming+Soon) 字型。
- [`android/`](../../android)：手機應用程式，使用 Kotlin。它用 MediaProjection 擷取螢幕和聲音，透過它的無障礙服務（`ControlService.kt`）控制手機，
  並在其他應用程式上方繪製標記。程式是應用程式的函式庫 `libadhoc_remotedesk.so`，由 `host/`（`src/android/`）建置。
- [`keymap/`](../../keymap)：鍵盤按鍵表。
- [`docs/`](../)：這份 README 的圖片。`npm run pictures` 從頁面自己的程式碼畫出它們，所以它們顯示的就是頁面現在的樣子，
  並且和頁面一樣會自己動。

</details>

<a id="generate"></a>

<details>
<summary>重新產生通訊協定程式碼</summary>

在您變更 `RemoteDesk.cs` 之後，請用 AdHocAgent 重新產生通訊協定程式碼：

```text
AdHocAgent RemoteDesk.cs generated
```

AdHocAgent 依照 `generated/RemoteDesk.md` 中的路由，把程式碼放進 `host/protocol` 和 `viewer/protocol`。在儲存庫的全新副本中，
那個檔案還沒有路由。要加入它們：

1. 在 `Machine` 那一行的結尾，加上 `[](/<folder of the repository>/host/protocol/)`。
2. 在 `Viewer` 那一行的結尾，加上 `[](/<folder of the repository>/viewer/protocol/)`。
3. 在同一個檔案中，開啟 rustfmt 步驟：把它的 `regexp-off` 改成 `regexp`。
4. 對 `RemoteDesk.md` 執行 AdHocAgent。

`generated/` 資料夾不放進儲存庫，因為它的路徑屬於某一台電腦。

</details>

<details>
<summary>視訊、聲音和 Web Worker</summary>

視訊和聲音使用手寫的程式碼，而不是產生的 pack，這樣一個幀或一個封包不會配置任何記憶體：

- 兩端的 `Machine.VideoPacket`：`host/src/video.rs` 中和 `viewer/src/worker/video.ts` 中的 `Frame`。
- 頁面的 `AudioPacket`：`viewer/src/worker/sound.ts` 中的 `Sound`。

視訊的編解碼器和速度會跟隨檢視者：

- `Viewer.Hello.codecs` 列出頁面能解碼的編解碼器。對每個顯示器，`host/src/video.rs` 會取平台的編碼器（`host/src/<platform>/video.rs` 中的 `codecs()`）
  和它所有檢視者都有的最佳編解碼器。`Machine.VideoFormat.codec` 告訴頁面它會得到哪一個。
- `host/src/video.rs` 中的 `Congestion` 依檢視者回報的往返時間設定位元率。`Viewer.VideoControl.max_kbps`
  是 **流量** 按鈕設定的上限。

`RemoteDesk.cs` 在主機的註解中，於 `--` 之後列出這些 pack。程式在 `host/protocol/gen/machine.rs` 的 `_allocator` 區塊中指定它們的型別，
而且當 AdHocAgent 重新產生程式碼時，已編輯的區塊會保留。

頁面的連線在 Web Worker（`viewer/src/worker/`）中執行。頁面本身負責螢幕、按鈕和輸入（`viewer/src/*.ts`）。`npm run build` 把兩者放進 `viewer.js`，
然後把 `viewer.js` 放進 `AdHocRemoteDesk.html`。

</details>

<a id="license"></a>

## 授權條款

AdHoc RemoteDesk 依 [PolyForm Shield License 1.0.0](../../LICENSE) 授權。

您可以將它用於任何目的，也可以修改它並散布給他人，但不得用它來提供與其競爭的產品。是否競爭依功能判斷：做相同工作的產品就是競爭，免費的產品也一樣。

`host/protocol/lib` 和 `viewer/protocol/lib` 中的通訊協定執行階段函式庫使用相同的授權條款。AdHoc 產生的程式碼（`gen` 資料夾）沒有任何限制。第三方部分保留各自的授權條款。

程式、頁面和應用程式中包含的第三方軟體及其授權條款：[THIRD_PARTY_NOTICES.md](../../THIRD_PARTY_NOTICES.md)
