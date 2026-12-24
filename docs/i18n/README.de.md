# AdHoc RemoteDesk

<p align="center">
<a href="../../README.md">English</a> ·
<a href="README.zh-CN.md">简体中文</a> ·
<a href="README.zh-TW.md">繁體中文</a> ·
<a href="README.ja.md">日本語</a> ·
<a href="README.ko.md">한국어</a> ·
<b>Deutsch</b> ·
<a href="README.fr.md">Français</a> ·
<a href="README.es.md">Español</a> ·
<a href="README.pt.md">Português</a> ·
<a href="README.it.md">Italiano</a>
</p>

Sehen und steuern Sie einen Computer oder ein Smartphone im Browser. Der Remotecomputer kann unter Windows, Linux, macOS oder
Android laufen. Auf Ihrer Seite installieren Sie nichts: Die Seite läuft in Chrome oder Edge, auf einem Computer, einem Tablet
oder einem Smartphone. Die Verbindung ist Ende-zu-Ende-verschlüsselt.

AdHoc RemoteDesk ist Ihr eigenes TeamViewer oder AnyDesk. Es bietet dieselbe Hilfe aus der Ferne, aber kein Unternehmen steht
dazwischen. Auf dem Remotecomputer läuft ein Programm (auf einem Smartphone eine App), und Sie öffnen eine Seite. Die Seite und
das Programm finden sich von selbst: im selben Netzwerk, über das Internet, über ein eigenes Relay oder direkt.

| | TeamViewer, AnyDesk und Ähnliche | AdHoc RemoteDesk |
|:--|:--|:--|
| Wer Sie verbindet | die Server des Unternehmens, über die Geräte-ID | niemand: Die Seite und das Programm treffen sich direkt oder über ein Relay, das Sie selbst betreiben |
| Was Sie zum Verbinden brauchen | eine ID und ein Kennwort aus deren Dienst | den Verbindungscode, den das Programm ausgibt, mit dem Token darin |
| Auf Ihrem Gerät | deren Anwendung | eine Seite in Chrome oder Edge, auf einem Computer oder einem Smartphone: eine Datei, `AdHocRemoteDesk.html` |

Im Bild stehen Ihr Gerät und der Remotecomputer jeweils hinter einem Router. Bildschirm, Ton, Zwischenablage und Dateien
kommen zu Ihnen, und Ihre Tastatur, Maus, Berührung und Ihr Mikrofon gehen an den Remotecomputer.

![Sie sehen und steuern den Remotecomputer im Browser, über das Internet](../overview.svg)

> [!IMPORTANT]
> **AdHoc RemoteDesk wurde mit [AdHoc](https://github.com/AdHoc-Protocol/AdHoc-protocol) gebaut, einem Generator für
> Netzwerkcode. Ohne AdHoc gäbe es dieses Projekt nicht.**
>
> Eine C#-Datei mit etwa 780 Zeilen, [`RemoteDesk.cs`](../../RemoteDesk.cs) im Stammverzeichnis des Repositorys, beschreibt die
> ganze Netzwerkschicht. Aus dieser Datei erzeugt AdHoc etwa 79 000 Zeilen Netzwerkcode in Rust und TypeScript.
>
> **Jeder kann das Protokoll erweitern und in etwa fünf Minuten eine beliebige Funktion hinzufügen.** Siehe [Gebaut mit AdHoc](#built-with-adhoc).

## Funktionen

- **Sehen und steuern.** Sie sehen den Bildschirm und bedienen ihn mit Tastatur, Maus und Berührung mit bis zu zehn Fingern. Einen
  großen Bildschirm sehen Sie Pixel für Pixel oder zoomen mit zwei Fingern hinein.
- **Ton in beide Richtungen.** Ihr Gerät spielt den Ton des Remotecomputers ab, und die Lautsprecher des Remotecomputers spielen
  Ihr Mikrofon ab. Der Ton ist komprimiert (Opus) und daher auch über das Internet klar.
- **Zwischenablage in beide Richtungen.** Kopieren Sie Text, ein Bild oder Dateien auf der einen Seite und fügen Sie sie auf der
  anderen ein.
- **Dateien in beide Richtungen.** Senden Sie Dateien an den Remotecomputer, oder lassen Sie den Benutzer dort eine Datei für Sie
  auswählen.
- **Niemand muss dort sein.** Das Programm kann mit Windows als Dienst starten. Dann verbinden Sie sich nach einem Neustart, am
  Anmeldebildschirm und in den Abfragen von Windows (UAC), ohne dass jemand am Remotecomputer sitzt.
- **Neustart und Aufwecken.** Starten Sie den Remotecomputer von der Seite aus neu und verbinden Sie sich erneut, sobald er wieder
  da ist. Wecken Sie einen schlafenden Computer über einen anderen Computer in seinem Netzwerk (Wake-on-LAN).
- **Sichtschutz.** Der Bildschirm des Remotecomputers wird für alle vor Ort schwarz, und seine eigene Maus und Tastatur reagieren
  nicht, solange Sie arbeiten (Windows).
- **Der Benutzer des Remotecomputers entscheidet.** Er legt fest, was Betrachter dürfen: steuern, Zwischenablage, Dateien, Ton,
  Mikrofon, Sichtschutz, Neustart.
- **Über den Bildschirm zeichnen.** Zeigen Sie dem Benutzer des Remotecomputers, wo er tippen soll, statt es zu erklären. Ihre
  Linien, Ringe und Pfeile verblassen von selbst.
- **Mehrere gleichzeitig.** Bis zu 8 Betrachter können sich mit einem Computer verbinden, und einer von ihnen steuert ihn. Eine
  Seite hält mehrere Computer: in Registerkarten, in einem Mosaik, schwebend oder jeden in einem eigenen Fenster.
- **Smartphones in beide Richtungen.** Ein Android-Smartphone ist ein Remotecomputer wie jeder andere. Sie sehen und steuern es,
  mit seinen Tasten „Zurück“, „Start“ und „Zuletzt verwendete Apps“. Ein Smartphone kann auch Ihr Gerät sein: Die Seite in seinem
  Browser steuert einen Computer. Eine Tastenreihe liefert die Tasten, die ein Smartphone nicht hat (Ctrl, Alt, Win, Esc, F1-F12).
- **Kein Unternehmen dazwischen.** Die Seite und das Programm treffen sich direkt oder über ein Relay, das Sie selbst betreiben.
  Alle Daten zwischen ihnen sind verschlüsselt ([Noise](https://noiseprotocol.org/)), und nur wer das Token hat, kommt hinein.
- **Der Verbindungscode per Kamera.** Das Programm zeigt seinen Verbindungscode auch als QR-Code. Die Seite auf einem Smartphone
  liest den Code mit der Kamera und speichert den Computer unter einem Namen, den Sie vergeben. Beim nächsten Mal verbindet ein
  Druck erneut.
- **Ein Relay auch für andere Server.** Auf Weg ③ kann das Relay statt zu AdHoc RemoteDesk auch zum Remotedesktop von Windows,
  zu SSH oder zu einem beliebigen anderen Port führen. Dann verbinden Sie sich mit dem eigenen Programm des jeweiligen Servers.

<a id="built-with-adhoc"></a>

## Gebaut mit AdHoc

AdHoc RemoteDesk gibt es dank [AdHoc](https://github.com/AdHoc-Protocol/AdHoc-protocol). AdHoc ist ein Codegenerator für
binäre Protokolle. Sie beschreiben die Netzwerkschicht eines ganzen Systems in einer C#-Datei. Dann erzeugt AdHoc den
Netzwerkcode in den Sprachen, die Sie auswählen.

AdHoc RemoteDesk hat eine solche Datei, [`RemoteDesk.cs`](../../RemoteDesk.cs). Sie beschreibt das Programm, die Seite, jede
Nachricht zwischen ihnen und den Ablauf der Sitzung. Aus dieser Datei erzeugt AdHoc:

- den Netzwerkcode des Programms in Rust (die Android-App nutzt denselben Code),
- den Netzwerkcode der Seite in TypeScript,
- die binären Nachrichten, klein auf der Leitung und auf beiden Seiten Byte für Byte gleich,
- die Verschlüsselung: den Noise-XX-Handshake, die Schlüsselprüfung und das Token,
- den Transport: WebSocket, TCP und das Treffen bei AdHoc Relay.

**Lesen Sie die Beschreibung des Protokolls: [`RemoteDesk.cs`](../../RemoteDesk.cs).** Sie liegt im Stammverzeichnis des
Repositorys. Ihre Kommentare erklären jeden Teil, sodass Sie sie auch lesen können, wenn Sie AdHoc nicht kennen.

**Vergleichen Sie sie dann mit dem erzeugten Code.** Öffnen Sie die Beschreibung und den erzeugten Code nebeneinander. Jedes Pack
der Beschreibung wird zu einer Struktur in Rust und zu einer Klasse in TypeScript, mit denselben Feldern und denselben
Kommentaren:

| In `RemoteDesk.cs` | In Rust, für das Programm | In TypeScript, für die Seite |
|:--|:--|:--|
| Das Pack `Viewer.Hello`, die Anmeldung | [`viewer_hello.rs`](../../host/protocol/gen/__/viewer_hello.rs) | [`Viewer_Hello.ts`](../../viewer/protocol/gen/__/Viewer_Hello.ts) |
| Alle Packs | [`host/protocol/gen/__/`](../../host/protocol/gen/__/) | [`viewer/protocol/gen/__/`](../../viewer/protocol/gen/__/) |
| Die Verbindung `Session` und ihre Zustände | [`host/protocol/gen/session/`](../../host/protocol/gen/session/) | [`viewer/protocol/gen/Session/`](../../viewer/protocol/gen/Session/) |
| Die Laufzeit von AdHoc: Sockets, WebSocket, Noise, das Relay | [`host/protocol/lib/`](../../host/protocol/lib/), [`host/src/lib_extra/`](../../host/src/lib_extra/) | [`viewer/protocol/lib/`](../../viewer/protocol/lib/) |

| Teil | Zeilen | Wer ihn schreibt |
|:--|--:|:--|
| `RemoteDesk.cs`, die Beschreibung der Netzwerkschicht, mit ihren Kommentaren | etwa 780 | ein Mensch |
| Der Netzwerkcode in Rust und TypeScript | etwa 79 000 | AdHoc |
| Der Bildschirm, der Ton, die Eingabe und die Seite | etwa 25 000 | ein Mensch |

Ohne AdHoc schreibt ein Mensch den Netzwerkcode zweimal, in Rust und in TypeScript. Dann muss er beide bei jeder Änderung
abgleichen, denn ein falsches Byte bricht die Verbindung. Mit AdHoc ist eine Änderung ein paar Zeilen in der Beschreibung, und
AdHoc erzeugt den Code für beide Seiten neu.

### Eine Funktion in fünf Minuten hinzufügen

Jeder kann das Protokoll erweitern und die Funktion hinzufügen, die er braucht, in etwa fünf Minuten. Sie schreiben keinen
Netzwerkcode von Hand. Dies sind zum Beispiel alle Schritte, damit die Seite dem Programm eine kurze Notiz senden kann:

1. **In [`RemoteDesk.cs`](../../RemoteDesk.cs)** fügen Sie für die Nachricht eine Klasse bei der Seite hinzu, die sie sendet. Die
   Seite sendet die Notiz, also kommt die Klasse in `Viewer`:

   ```csharp
   public class Note { [D(+256)] string text; }
   ```

2. **In derselben Datei** fügen Sie den Namen `Viewer.Note` zur Liste des Sitzungszustands `Working` hinzu. Dann kann die Seite
   die Nachricht senden, solange die Sitzung offen ist.
3. **Erzeugen Sie den Code neu** mit AdHocAgent: siehe [Den Protokollcode neu erzeugen](#generate). AdHoc schreibt den neuen
   Code für beide Seiten.
4. **Senden Sie die Nachricht auf der einen Seite und nehmen Sie sie auf der anderen entgegen.** Die Seite ruft `send_Viewer_Note`
   auf. Das Programm fügt seinen Handler zu `on_receive_d::Viewer_Note` hinzu.

Die Nachricht geht binär und verschlüsselt, und beide Seiten prüfen ihre Größe (höchstens 256 Zeichen in `text`).

**Bauen Sie ein eigenes vernetztes Programm?** Beschreiben Sie seine Netzwerkschicht in einer Datei und lassen Sie
[AdHoc](https://github.com/AdHoc-Protocol/AdHoc-protocol) den Code schreiben.

## Inhalt

| Abschnitt | Was darin steht |
|:--|:--|
| [Schnellstart](#quick-start) | Herunterladen und installieren.<br>Einen Computer steuern, ein Smartphone steuern oder von einem Smartphone aus steuern |
| [Der erste Start](#the-first-start) | Was der Benutzer des Remotecomputers beim ersten Start erlaubt, auf jedem System |
| [Einstellungen des Programms](#settings-of-the-program) | Was Betrachter dürfen.<br>Mit Windows starten: verbinden, ohne dass jemand dort ist |
| [So verbinden Sie sich](#how-to-connect) | Welcher Weg der richtige ist.<br>Jeder Weg Schritt für Schritt, mit Bildern |
| [Beim Verbinden](#when-you-connect) | Verschlüsselung, der Schlüssel, das Token |
| [Ihre Computer](#your-computers) | Das Smartphone liest den QR-Code des Verbindungscodes.<br>Die Seite speichert Computer unter Namen: Ein Druck verbindet |
| [In einer Sitzung](#in-a-session) | Die Leiste, Zeichnen, mehrere Betrachter, mehrere Computer |
| [Android](#android) | Ein Smartphone als Remotecomputer, was darauf zu erlauben ist, ein Smartphone als Ihr Gerät |
| [Programmoptionen](#program-options) | Optionen für eine Konsole, ein Skript oder einen Dienst |
| [Sicherheit](#safety) | Wer hineinkommt und was wo gespeichert wird |
| [Wenn etwas schiefgeht](#when-something-goes-wrong) | Was die Seite und das Programm sagen und was zu tun ist |
| [Grenzen](#limits) | Was nicht funktioniert und wo |
| [Erstellen](#building) | Für Entwickler |
| [Lizenz](#license) | Die Lizenz des Produkts |

<a id="quick-start"></a>

## Schnellstart

<a id="download"></a>

### Herunterladen

Laden Sie die Dateien, die Sie brauchen, vom [neuesten Release](https://github.com/AdHoc-Protocol/AdHocRemoteDesk/releases/latest) herunter:

| Für | Datei |
|:--|:--|
| Den Remotecomputer mit Windows | [`adhoc-remotedesk-windows-x64.zip`](https://github.com/AdHoc-Protocol/AdHocRemoteDesk/releases/latest/download/adhoc-remotedesk-windows-x64.zip) |
| Den Remotecomputer mit 32-Bit-Windows | [`adhoc-remotedesk-windows-x86.zip`](https://github.com/AdHoc-Protocol/AdHocRemoteDesk/releases/latest/download/adhoc-remotedesk-windows-x86.zip) |
| Den Remotecomputer mit Windows auf ARM | [`adhoc-remotedesk-windows-arm64.zip`](https://github.com/AdHoc-Protocol/AdHocRemoteDesk/releases/latest/download/adhoc-remotedesk-windows-arm64.zip) |
| Den Remotecomputer mit Linux | [`adhoc-remotedesk-linux-x64.tar.gz`](https://github.com/AdHoc-Protocol/AdHocRemoteDesk/releases/latest/download/adhoc-remotedesk-linux-x64.tar.gz) |
| Den Remotecomputer mit macOS, Apple Silicon | [`adhoc-remotedesk-macos-arm64.tar.gz`](https://github.com/AdHoc-Protocol/AdHocRemoteDesk/releases/latest/download/adhoc-remotedesk-macos-arm64.tar.gz) |
| Den Remotecomputer mit macOS, Intel | [`adhoc-remotedesk-macos-x64.tar.gz`](https://github.com/AdHoc-Protocol/AdHocRemoteDesk/releases/latest/download/adhoc-remotedesk-macos-x64.tar.gz) |
| Das Remote-Smartphone oder -Tablet mit Android 10 oder neuer | [`AdHocRemoteDesk.apk`](https://github.com/AdHoc-Protocol/AdHocRemoteDesk/releases/latest/download/AdHocRemoteDesk.apk) |
| Ihr Gerät: ein Computer, ein Tablet, ein Smartphone | [`AdHocRemoteDesk.html`](https://github.com/AdHoc-Protocol/AdHocRemoteDesk/releases/latest/download/AdHocRemoteDesk.html): die Seite, in einer Datei |

Entpacken Sie das Programm in einen eigenen Ordner. Die Verschlüsselungsbibliothek neben dem Programm gehört zum Programm,
verschieben Sie sie daher nicht. Das Release enthält auch `SHA256SUMS.txt` mit der SHA-256 jeder Datei, um einen Download zu
prüfen. Sie können auch alle Dateien selbst erstellen, siehe [Erstellen](#building).

Brauchen Sie nur den Remotedesktop von Windows, SSH oder einen anderen Port über ein Relay, ohne AdHoc RemoteDesk? Dann
erledigen die kleinen Skripte von [AdHoc Relay](https://github.com/AdHoc-Protocol/AdHocRelay#any-port-of-the-server) das allein,
und Sie installieren sonst nichts. Das Programm `adhoc-remotedesk` kann dasselbe ebenfalls: siehe [Das Relay für andere Server](#relay).

<a id="macos-not-opened"></a>
Unter macOS startet `adhoc-remotedesk`, mit einem Browser heruntergeladen, nicht per Doppelklick: macOS zeigt **„adhoc-remotedesk“ nicht geöffnet – Apple konnte nicht überprüfen, ob „adhoc-remotedesk“ frei von Schadsoftware ist**.

<details>
<summary>macOS: So starten Sie das Programm</summary>

Der Browser markiert jede Datei, die er herunterlädt. macOS öffnet ein markiertes Programm nur, wenn es mit einer Apple Developer
ID signiert ist. `adhoc-remotedesk` ist aber nicht signiert.

Am einfachsten laden Sie das Programm mit Terminal herunter, nicht mit einem Browser. `curl` markiert nicht, was es herunterlädt,
daher hält macOS das Programm nicht an. Eine Zeile lädt das Programm herunter, entpackt es und startet es:

- Apple Silicon (M1, M2 und neuer):

  ```bash
  mkdir -p ~/adhoc-remotedesk && cd ~/adhoc-remotedesk && curl -L https://github.com/AdHoc-Protocol/AdHocRemoteDesk/releases/latest/download/adhoc-remotedesk-macos-arm64.tar.gz | tar -xz && ./adhoc-remotedesk
  ```

- Intel:

  ```bash
  mkdir -p ~/adhoc-remotedesk && cd ~/adhoc-remotedesk && curl -L https://github.com/AdHoc-Protocol/AdHocRemoteDesk/releases/latest/download/adhoc-remotedesk-macos-x64.tar.gz | tar -xz && ./adhoc-remotedesk
  ```

Um das Programm beim nächsten Mal zu starten, geben Sie `~/adhoc-remotedesk/adhoc-remotedesk` in Terminal ein. Oder doppelklicken
Sie im Ordner `adhoc-remotedesk` Ihres Home-Ordners auf `adhoc-remotedesk`. Dieselbe Zeile aktualisiert das Programm auf die
neueste Version.

Haben Sie das Programm schon mit einem Browser heruntergeladen, drücken Sie in der Meldung auf **Fertig**. Gehen Sie dann auf
einem dieser Wege vor:

- Entfernen Sie die Markierung vom Ordner des Programms. Das entfernt sie vom Programm und von seiner Bibliothek zugleich. Geben
  Sie in Terminal `xattr -dr com.apple.quarantine ` mit einem Leerzeichen am Ende ein, ziehen Sie den Ordner des Programms in das
  Fenster und drücken Sie **Return**:

  ```bash
  xattr -dr com.apple.quarantine ~/Downloads/adhoc-remotedesk-macos-arm64
  ```

- Oder öffnen Sie ohne Terminal Systemeinstellungen > Datenschutz & Sicherheit. Drücken Sie unten bei **„adhoc-remotedesk“ wurde
  blockiert** auf **Trotzdem öffnen** und geben Sie Ihr Kennwort ein. Danach kann macOS die Verschlüsselungsbibliothek auf
  dieselbe Weise anhalten: Tun Sie dasselbe noch einmal für die Bibliothek.

❌ Unter neueren macOS-Versionen lässt ein Rechtsklick und **Öffnen** ein Programm nicht mehr durch.

</details>

### Installieren

Die Dateien aus [Herunterladen](#download) laufen so, wie sie sind, ein Installationsprogramm ist also nicht nötig. Jedes System
hat aber auch ein Installationsprogramm oder ein Skript, das das Programm an seinen Platz legt und mit Ihrer Sitzung startet. Ihre
Quellen liegen im Ordner [`packaging`](../../packaging).

**Windows.** Laden Sie `adhoc-remotedesk-windows-x64-setup.exe` herunter und führen Sie es als Administrator aus. Für 32-Bit-Windows
nehmen Sie `adhoc-remotedesk-windows-x86-setup.exe`. Für Windows auf ARM nehmen Sie `adhoc-remotedesk-windows-arm64-setup.exe`. Das
Installationsprogramm ist nicht signiert, daher kann SmartScreen **Der Computer wurde durch Windows geschützt** anzeigen: Drücken Sie
auf **Weitere Informationen** und dann auf **Trotzdem ausführen**. Das Installationsprogramm:

- kopiert das Programm und seine Bibliothek nach `C:\Program Files\AdHoc RemoteDesk` und fügt einen Eintrag im Startmenü hinzu.
  Der Eintrag verlangt bei jedem Start Administratorrechte, weil das Programm seinen Schlüssel neben sich speichert;
- fügt eine Regel der Windows-Firewall für den TCP- und UDP-Port `8765` in privaten Netzwerken und Domänennetzwerken hinzu. Windows fragt
  nur nach der Firewall, wenn ein Benutzer das Programm startet. Ein Dienst bekommt keine Frage, daher braucht er die Regel;
- erstellt auf Wunsch den Dienst ([Start with Windows](#start-with-windows)).

Das Deinstallationsprogramm entfernt das Programm, den Dienst und die Regel. Den Schlüssel und die Einstellungen behält es.
Drücken Sie auf **Ja**, wenn es fragt, ob es sie auch löschen soll. Um den Port der Regel zu ändern, führen Sie `firewall.ps1`
aus dem Ordner des Programms als Administrator aus, zum Beispiel
`powershell -ExecutionPolicy Bypass -File firewall.ps1 -Action Add -Port 9000`.

Für eine unbeaufsichtigte Installation oder Deinstallation verwenden Sie diese Optionen. `/TASKS` nennt die auszuführenden
Aufgaben: `firewall`, `service`, `elevate`, `desktopicon`.

```text
adhoc-remotedesk-windows-x64-setup.exe /VERYSILENT /SUPPRESSMSGBOXES /NORESTART /TASKS="firewall,service"
"C:\Program Files\AdHoc RemoteDesk\unins000.exe" /VERYSILENT /SUPPRESSMSGBOXES /NORESTART /PURGE
```

`/PURGE` löscht auch den Schlüssel und die Einstellungen. Verwenden Sie nicht `/DIR`: Der Dienst läuft immer aus
`C:\Program Files\AdHoc RemoteDesk`.

**Linux.** Laden Sie unter Debian und Ubuntu `adhoc-remotedesk-linux-x64.deb` herunter und installieren Sie es. Starten Sie dann
das Programm oder aktivieren Sie seinen Dienst:

```bash
sudo apt install ./adhoc-remotedesk-linux-x64.deb
adhoc-remotedesk
systemctl --user enable --now adhoc-remotedesk
```

Der Dienst ist ein Dienst des Benutzers, nicht des Systems. Er startet mit Ihrer grafischen Sitzung, weil das Programm den
Bildschirm und die Eingabe dieser Sitzung erfasst. Ein Dienst des Systems hat keine Sitzung und kann das nicht. Aktivieren Sie auf
einem Computer, an dem niemand sitzt, die automatische Anmeldung der Arbeitsumgebung. Den Verbindungscode zum Weitergeben finden
Sie in `journalctl --user -u adhoc-remotedesk`. Schreiben Sie die [Optionen](#program-options) in
`~/.config/adhoc-remotedesk/options`, in eine Zeile, etwa
`ADHOC_OPTIONS=--relay Tr7kQ2xZp4Lm9sWd>router.example.org:40000>`. Das Programm speichert seinen Schlüssel und seine
Einstellungen in `~/.local/share/adhoc-remotedesk`. Für andere Distributionen entpacken Sie `adhoc-remotedesk-linux-x64.tar.gz`
und führen in seinem Ordner `./install.sh` aus. Es installiert für Sie oder mit `sudo` für alle Benutzer. Den Dienst aktiviert es
nur mit `--enable`.

**macOS.** Entpacken Sie `adhoc-remotedesk-macos-arm64.tar.gz` (oder `-x64` für Intel) und führen Sie in seinem Ordner
`./install.sh` aus. Es legt das Programm in `~/Library/Application Support/AdHoc RemoteDesk` ab und fügt einen Agenten hinzu, der
bei der Anmeldung startet. Den Agenten startet es nur mit `--enable`. Der erste Start braucht die Berechtigungen aus
[Der erste Start](#the-first-start): **Bildschirmaufnahme** und **Bedienungshilfen**.

### Einen Computer steuern

Diese Schritte verbinden Sie, wenn sich der Remotecomputer und Ihr Gerät im selben Zuhause oder Büro befinden.

1. **Auf dem Remotecomputer** doppelklicken Sie auf `adhoc-remotedesk` (`adhoc-remotedesk.exe` unter Windows). Das Programm öffnet
   sein Fenster und fragt, wie Sie sich verbinden.
2. **Auf dem Remotecomputer** drücken Sie die Nummer des Weges: **1** für ein Zuhause oder Büro. Die Taste allein ist die Antwort,
   drücken Sie danach also nicht **Enter**.

   ```text
    🧭 How will the viewer reach this computer?

       1  🏠  From this network   the same home or office
       2  🌍  From the internet   this computer or its router has a public address
       3  🤝  Relay               AdHoc Relay on a router of yours
       4  ⚡  Direct              nothing to set up

    Press 1, 2, 3 or 4 › 1  🏠 From this network
   ```

   Das Programm zeigt den Verbindungscode in einem Rahmen und legt ihn in die Zwischenablage. Der Verbindungscode enthält alles,
   was die Seite braucht: die Adresse, den Port und, nach `/`, das Token.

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

3. **Auf dem Remotecomputer** fügen Sie den Verbindungscode in eine Nachricht ein und senden ihn an den, der sich verbindet.
4. **Auf Ihrem Gerät** öffnen Sie `AdHocRemoteDesk.html` in Chrome oder Edge.
5. **Auf Ihrem Gerät** drücken Sie die Nummer, die der Remotecomputer gedrückt hat, hier **1**.
6. **Auf Ihrem Gerät** fügen Sie den Verbindungscode, so wie er kam, in das Feld auf dem Pfeil vom Remotecomputer ein. Dieses Feld
   trägt die Beschriftung **Sein Verbindungscode kommt zu Ihnen: hier einfügen**.

   Die Seite verbindet sich sofort, und Sie drücken nichts weiter. Ein Verbindungscode, den Sie von Hand eingeben, verbindet beim
   Drücken von **Enter**.

Nachdem Sie den Verbindungscode eingefügt haben, sieht die Seite so aus:

![Weg 1 auf der Seite: Der Verbindungscode ist eingefügt, und die Seite erreicht den Remotecomputer im selben Netzwerk](../page-1-ready.svg)

Das Bild zeigt, was auf dem gewählten Weg geschieht. Es zeichnet Ihren Computer, den Remotecomputer, ihre Router und das, was
dazwischen liegt: ein Haus für ein Netzwerk oder eine Wolke für das Internet. Die Farben zeigen den Zustand jedes Teils:

- **Orange**: Die Seite wartet auf diesen Teil.
- **Blau**: Dieser Teil ist unterwegs, und Licht läuft entlang seines Pfades.
- **Grün**: Dieser Teil ist fertig, und Impulse laufen in beide Richtungen entlang seines Pfades.
- **Blass**: Dieser Teil ist ausgefallen, und sein Impuls bricht ab. Die Worte daneben sagen, was zu prüfen ist.

Die Wege ②, ③ und ④ in [So verbinden Sie sich](#how-to-connect) zeigen eigene Bilder. Auf der Seite öffnet **Was im Detail passiert**
unter dem Bild das Protokoll jedes Schritts: die Adressen, die Zeiten und die Antworten der STUN-Server.

❌ Die Adresse allein genügt nicht, denn ohne das Token lässt der Remotecomputer niemanden hinein. Senden Sie den ganzen
Verbindungscode oder sowohl die Adresse als auch das Token.

Das Fenster des Programms merkt sich Ihre Antwort, daher genügt beim nächsten Mal **Enter**. Auf Weg ③ fügen Sie den Relay-Code
nur einmal ein: den einen Code, den die Seite von AdHoc Relay kopiert, etwa `Tr7kQ2xZp4Lm9sWd👉router.example.org:40000👉`. Danach
bietet ihn das Programm erneut an. Das Programm speichert, was es sich merkt, in `adhoc-remotedesk.settings`, neben dem Programm.
Das Fenster bleibt offen, solange das Programm läuft, und das Schließen des Fensters beendet das Programm.

Mehr ist nicht nötig, wenn beide im selben Zuhause oder Büro sind. Aus einem anderen Netzwerk siehe [So verbinden Sie sich](#how-to-connect),
das vier Wege erklärt.

### Ein Smartphone steuern

1. **Auf dem Smartphone** installieren Sie `AdHocRemoteDesk.apk` und öffnen es. Android fragt einmalig, ob Apps aus dieser Quelle
   erlaubt sind.
2. **Auf dem Smartphone** wählen Sie den Weg wie auf einem Computer und drücken **Show this screen**.
3. **Auf dem Smartphone** wählen Sie im Android-Fenster **den gesamten Bildschirm** und drücken dann **Jetzt starten**.
4. **Auf dem Smartphone** senden Sie den Verbindungscode an den, der sich verbindet. Der Verbindungscode liegt sofort in der
   Zwischenablage des Smartphones, und **Share** unter dem Verbindungscode gibt ihn an einen Messenger weiter.
5. **Auf Ihrem Gerät** öffnen Sie die Seite, drücken die Nummer des Weges und fügen den Verbindungscode ein. Sie sehen den
   Bildschirm des Smartphones.
6. **Auf dem Smartphone, einmalig,** erlaubt der Benutzer des Remotecomputers in den Einstellungen des Smartphones zwei Dinge.
   Dann können Sie das Smartphone steuern und darüber zeichnen. Siehe [Was auf dem Smartphone zu erlauben ist](#what-to-allow-on-the-phone).

### Von einem Smartphone aus steuern

Öffnen Sie `AdHocRemoteDesk.html` in Chrome auf Ihrem Smartphone oder Tablet und fügen Sie den Verbindungscode des
Remotecomputers ein, wie auf einem Computer.

Wenn Sie neben dem Remotecomputer stehen, kann das Smartphone den Verbindungscode mit seiner Kamera lesen:

1. **Auf Ihrem Smartphone** drücken Sie neben dem Feld für den Verbindungscode auf **📷 Scannen**.
2. **Auf Ihrem Smartphone** richten Sie die Kamera auf den QR-Code, den das Programm unter seinem Verbindungscode zeigt.
3. **Auf Ihrem Smartphone** fragt die Seite **Welcher Computer ist das?**: Geben Sie einen Namen ein. Die Seite speichert den
   Computer unter diesem Namen, siehe [Ihre Computer](#your-computers).

Auf einem Smartphone passt sich die Leiste dem schmalen Bildschirm an, Ihre Finger arbeiten als Berührung, und zwei Finger
zoomen. Siehe [Ein Smartphone als Ihr Gerät](#a-phone-as-your-device).

<a id="the-first-start"></a>

## Der erste Start

Auf manchen Systemen muss der Benutzer des Remotecomputers beim ersten Start die Bildschirmfreigabe erlauben. Android fragt bei
jedem Start erneut:

| System des Remotecomputers | Was der Benutzer des Remotecomputers tut |
|:--|:--|
| Windows | Nichts.<br>Wenn Windows fragt, ob `adhoc-remotedesk` Verbindungen empfangen darf, erlaubt er es |
| Linux mit X11 | Nichts |
| Linux mit Wayland | Erlaubt im Dialog der Arbeitsumgebung die Freigabe des Bildschirms und der Eingabe.<br>Das Programm merkt sich die Antwort |
| macOS | Aktiviert für das Programm **Bildschirmaufnahme** und **Bedienungshilfen** in Systemeinstellungen > Datenschutz & Sicherheit.<br>Startet dann das Programm erneut |
| Android | Erlaubt bei jedem Start die Anzeige des Bildschirms, denn Android fragt jedes Mal.<br>Einmalig: aktiviert die Steuerung in den Bedienungshilfen und erlaubt der App, über anderen Apps anzuzeigen, für die Markierungen, die Sie zeichnen |

<a id="settings-of-the-program"></a>

## Einstellungen des Programms

Drücken Sie im Fenster des Programms bei der ersten Frage **5** für die Einstellungen. Drücken Sie eine Nummer, um einen Eintrag
ein- oder auszuschalten, oder **9** für ein neues Token. Drücken Sie **Enter**, um zurückzugehen. Das Programm speichert die
Einstellungen und das Token in `adhoc-remotedesk.settings`, neben dem Programm.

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

**What the viewer may do (1-7).** Was der Benutzer des Remotecomputers ausschaltet (⛔), lehnt das Programm ab, und die Seite
bietet es nicht an. Ist **1** ausgeschaltet, sehen Sie nur zu. Von einer Konsole oder einem Skript aus bewirkt `--deny` dasselbe
(siehe [Programmoptionen](#program-options)). Läuft das Programm als Dienst, übernimmt es eine Änderung, wenn Sie den Dienst
mit **8** aus- und wieder einschalten.

**Browse (0).** Dieser Eintrag ist zuerst ausgeschaltet. Ist er eingeschaltet, kann ein Betrachter, der den Computer steuert,
den Dateibereich der Seite nutzen: Er öffnet die Laufwerke und Ordner des Computers, erstellt einen Ordner, holt Dateien und
Ordner daraus und wählt den Ordner für die Dateien, die er sendet. „Browse“ funktioniert nur, wenn Eintrag **3**
eingeschaltet ist. Das Programm liest und schreibt mit den Rechten des Benutzers an der Konsole. Von einer Konsole oder einem
Skript aus bewirkt `--allow browse` dasselbe.

**Change (m).** Dieser Eintrag ist zuerst ausgeschaltet. Ist er eingeschaltet, kann ein Betrachter, der den Computer steuert,
auch die Dateien und Ordner umbenennen, verschieben, kopieren und löschen, die er im Dateibereich sieht. „Change“ funktioniert nur,
wenn **Browse** eingeschaltet ist, und das Menü sagt es, wenn es das nicht ist. Löschen legt das Element in den Papierkorb
des Benutzers an der Konsole und löscht es nie endgültig. Von einer Konsole oder einem Skript aus bewirkt `--allow browse,modify`
dasselbe.

<a id="file-activity"></a>
**File activity (f).** Das Programm gibt für jedes Dateiereignis eine Zeile aus, in jeder Sprache auf Englisch: die Zeit
(Stunden, Minuten, Sekunden), den Betrachter, den vollständigen Pfad, die Größe und das Ergebnis. Die Ereignisse sind: ein Ordner aufgelistet, eine Datei
empfangen, eine Datei gesendet, ein Ordner erstellt, ein Element umbenannt, verschoben, kopiert oder gelöscht, ein Einfügen von
Dateien und jede Ablehnung. Wenn ein Betrachter geht oder den Computer nicht mehr steuert, gibt das Programm die Summe seiner
Dateiaktivität aus: wie viele Ordner, Dateien und Bytes und wie viele Ablehnungen. Das Programm behält die letzten 5000 Zeilen.
Drücken Sie in diesem Menü **f** oder, während das Programm läuft, **F**, um sie erneut auszugeben. Ein Name, den ein Betrachter
gewählt hat, wird bereinigt angezeigt: Ein Steuerzeichen, ein Zeichen, das den Text umdreht, und ein Zeilenumbruch erscheinen als
Ersatzzeichen, sodass ein Name keine falsche Zeile erzeugen kann. Das Programm schreibt diese Zeilen nur in sein Fenster. Der
Dienst von Windows hat kein Fenster, die Zeilen gehen dort also verloren, und das Programm führt keine Datei darüber. Unter dem
Dienst enthält das Protokoll des Dienstes die übrigen Meldungen.

<a id="start-with-windows"></a>
**Start with Windows (8), nur Windows.** Das Programm wird zu einem Dienst von Windows. Dann gilt:

- Es startet mit Windows, bevor sich jemand anmeldet, und startet von selbst neu, wenn es anhält.
- Sie sehen und steuern den Anmeldebildschirm und die Abfragen von Windows (UAC). **Ctrl+Alt+Del** im Menü ⋯ funktioniert
  ebenfalls.
- Es verwendet das Token, das das Programm speichert, sodass der Verbindungscode von einem Start zum nächsten gleich bleibt.
- Sie können den Remotecomputer von der Seite aus neu starten und sich erneut verbinden, sobald er wieder da ist, ohne dass
  jemand dort ist.

So schalten Sie es ein:

1. **Der Benutzer des Remotecomputers** wählt zuerst den Weg (**1**, **2**, **3** oder **4**) und startet das Programm einmal. Der
   Dienst startet es auf diesem Weg.
2. **Der Benutzer des Remotecomputers** drückt **5**, dann **8**, und bestätigt in der Abfrage von Windows.
3. **Das Programm** kopiert sich nach `C:\Program Files\AdHoc RemoteDesk` und erstellt dort den Dienst. Es zeigt den
   Verbindungscode und legt ihn in die Zwischenablage.
4. **Der Benutzer des Remotecomputers** sendet Ihnen den Verbindungscode einmal. Er bleibt nach einem Neustart gleich.

Zum Ausschalten drücken Sie **5** und dann erneut **8**. Der Dienst schreibt, was er tut, in `adhoc-remotedesk-service.log`
in `C:\Program Files\AdHoc RemoteDesk`.

✅ Der Verbindungscode bleibt nach einem Neustart gleich auf Weg ③ mit einem [festen Port](#way-3), auf Weg ① und auf Weg ②,
wenn sich die Adresse nicht ändert.

❌ Weg ④ mit zwei Verbindungscodes braucht jemanden am Remotecomputer, der den Verbindungscode der Seite einfügt, und
funktioniert daher nicht, wenn niemand dort ist.

<a id="new-token"></a>
**New token (9).** Das Programm erzeugt sein Token beim ersten Start und speichert es, sodass sich das Token im
Verbindungscode nicht ändert. Drücken Sie **9**, wenn die zuvor weitergegebenen Verbindungscodes niemanden mehr hineinlassen
sollen. Das Programm erzeugt ein neues Token und zeigt den neuen Verbindungscode bei seinem nächsten Start. Läuft das Programm
als Dienst, schalten Sie den Dienst mit **8** aus und wieder ein.

<a id="how-to-connect"></a>

## So verbinden Sie sich

Es gibt vier Wege, sich zu verbinden. Welcher für Sie funktioniert, hängt davon ab, wo sich der Remotecomputer und Ihr Gerät
befinden. Finden Sie Ihren Fall in dieser Tabelle:

| Weg | Wann er passt | Was einzurichten ist | Der Verbindungscode, den Sie in die Seite einfügen |
|:--|:--|:--|:--|
| [1️⃣ Gleiches Netzwerk](#way-1) | Beide Geräte sind in einem Zuhause, einem Büro oder in einem Wi-Fi | Nichts | `192.168.1.20:8765/K7QM2XHP9RTA4WZD8CNE-24NDRCK9` |
| [2️⃣ Über das Internet](#way-2) | Der Remotecomputer hat eine öffentliche Adresse, oder sein Router leitet einen Port an ihn weiter | Ein weitergeleiteter Port | `203.0.113.7:8765/K7QM2XHP9RTA4WZD8CNE-24NDRCK9` |
| [3️⃣ Über AdHoc Relay](#way-3) | Beide Geräte sind hinter einem NAT, und niemand kann einen Port weiterleiten | Ein Relay, einmalig | `router.example.org:41933/K7QM2XHP9RTA4WZD8CNE-24NDRCK9` |
| [4️⃣ Direkt](#way-4) | Beide Geräte sind hinter einem NAT, und Sie haben kein Relay | Nichts | `203.0.113.7:8765/K7QM2XHP9RTA4WZD8CNE-24NDRCK9`, wenn der Router des Remotecomputers einen Port öffnet.<br>Sonst `rd1a.…`, die Antwort des Programms auf den Verbindungscode Ihrer Seite |

Auf den Wegen ①-③ und auf Weg ④ mit einem Verbindungscode baut Ihr Gerät die Verbindung zum Remotecomputer auf. Auf Weg ④ mit
zwei Verbindungscodes gehen die Seite und das Programm aufeinander zu.

Jeder Weg braucht das Token. Auf den Wegen ①-③ und auf Weg ④ mit einem Verbindungscode steht das Token im Verbindungscode, nach
`/`. Fügen Sie den ganzen Verbindungscode in die Seite ein, genau so, wie ihn das Programm ausgegeben hat. Auf Weg ④ mit zwei
Verbindungscodes trägt die Antwort des Programms das Token.

Die Smartphone-App bietet dieselben vier Wege als Kacheln an. Die Schritte sind gleich, aber auf dem Smartphone tippt der
Benutzer des Remotecomputers auf **Show this screen**, statt das Programm zu starten. Die App legt den Verbindungscode in die
Zwischenablage des Smartphones, und **Share** sendet ihn ebenfalls.

✅ Vielleicht möchten Sie sich später verbinden, Stunden oder Tage nachdem Sie den Verbindungscode erhalten haben. Dann muss der
Remotecomputer eingeschaltet bleiben und das Programm laufen. Solange das Programm läuft, hält es den Computer selbst vom
Energiesparmodus ab. Der Bildschirm kann dunkel werden, das hält das Programm nicht an. Ein von Hand ausgelöster Energiesparmodus oder ein
geschlossener Deckel versetzt den Computer aber weiterhin in den Energiesparmodus, und ein schlafender Computer lässt niemanden
hinein: [Wake-on-LAN](#your-computers) kann ihn aufwecken.

<a id="way-1"></a>

### 1️⃣ Gleiches Netzwerk

Nutzen Sie diesen Weg, wenn sich Ihr Gerät und der Remotecomputer im selben Netzwerk befinden: in einem Zuhause, einem Büro oder
in einem Wi-Fi.

1. **Der Benutzer des Remotecomputers** startet `adhoc-remotedesk` und drückt **1**. Das Programm gibt den Verbindungscode für
   dieses Netzwerk aus und legt ihn in die Zwischenablage, zum Beispiel `192.168.1.20:8765/K7QM2XHP9RTA4WZD8CNE-24NDRCK9`.
2. **Der Benutzer des Remotecomputers** sendet Ihnen den Verbindungscode. Das Token ist darin enthalten.
3. **Sie** drücken auf der Seite **1** und fügen den Verbindungscode in das Feld auf ihrem Pfeil ein. Die Seite verbindet sich.

Ist der Remotecomputer in mehreren Netzwerken (Kabel und Wi-Fi oder ein VPN), gibt das Programm seine Adresse in einem davon aus.
So finden Sie seine Adresse in einem anderen Netzwerk:

- **Windows**: Führen Sie `ipconfig` in einem Terminal aus und suchen Sie die Zeile `IPv4 Address` (im deutschen Windows
  `IPv4-Adresse`), etwa `192.168.1.20`.
- **Linux**: Führen Sie `ip -4 addr` aus und suchen Sie die `inet`-Zeile des Wi-Fi oder des Kabels.
- **macOS**: Öffnen Sie Systemeinstellungen > Netzwerk > die verwendete Verbindung > Details.

Befindet sich Ihr Gerät in diesem anderen Netzwerk, setzt der Benutzer des Remotecomputers diese Adresse in den Verbindungscode,
anstelle der ausgegebenen.

✅ Wenn Windows fragt, ob `adhoc-remotedesk` Verbindungen empfangen darf, erlaubt der Benutzer des Remotecomputers es für private
Netzwerke.

❌ Ein Gast-Wi-Fi hält seine Geräte oft voneinander getrennt: Nutzen Sie das Haupt-Wi-Fi.

<a id="way-2"></a>

### 2️⃣ Über das Internet

Nutzen Sie diesen Weg, wenn der Remotecomputer unter einer öffentlichen Adresse erreichbar ist. Das kann die eigene Adresse des
Computers sein, wie bei einem gemieteten Server. Oder es ist die Adresse seines Routers, der Port 8765 an den Computer
weitergibt.

1. **Auf dem Router des Remotecomputers** öffnen Sie seine Webseite (meist `http://192.168.1.1`). Leiten Sie den TCP-Port `8765`
   an die Adresse des Remotecomputers weiter, etwa `192.168.1.20`. Das Menü heißt Portweiterleitung, Virtuelle Server oder NAT.
2. **Finden Sie die öffentliche Adresse.** Der Router zeigt sie auf seiner Statusseite. Oder öffnen Sie auf dem Remotecomputer
   eine beliebige Seite „Wie lautet meine IP“.
3. **Der Benutzer des Remotecomputers** startet `adhoc-remotedesk`, drückt **2** und erlaubt das Programm in der Firewall, auch für
   öffentliche Netzwerke.
4. **Das Programm** fragt einen STUN-Server nach der öffentlichen Adresse. Dann gibt es den Verbindungscode mit dieser Adresse
   aus und legt ihn in die Zwischenablage.
   Kommt keine Antwort, gibt das Programm den Verbindungscode mit `<public address>` darin aus. Der Benutzer des Remotecomputers
   setzt die Adresse aus Schritt 2 an dessen Stelle: `203.0.113.7:8765/K7QM2XHP9RTA4WZD8CNE-24NDRCK9`.
5. **Der Benutzer des Remotecomputers** sendet Ihnen den Verbindungscode.
6. **Sie** drücken auf der Seite **2** und fügen den Verbindungscode in das Feld auf ihrem Pfeil ein. Die Seite verbindet sich.

✅ Ein Server mit einer öffentlichen Adresse braucht keinen Router. Nur Port 8765 muss in seiner Firewall offen sein.

Lässt der Router des Remotecomputers die Seite nicht herein, kennzeichnet die Seite den Remotecomputer als nicht erreicht. Sie
fragt `nicht erreicht: Ist der Port an seinem Router weitergeleitet und seine Adresse öffentlich?`

![Weg 2: Der Router des Remotecomputers lässt die Seite nicht herein, und die Seite sagt, was zu prüfen ist](../page-2-broken.svg)

❌ Manchmal gibt der Anbieter dem Router keine eigene öffentliche Adresse (CGNAT). Dann weicht die Adresse auf der Seite des
Routers von der Adresse ab, die „Wie lautet meine IP“ zeigt, und die Weiterleitung kann nicht funktionieren. Nutzen Sie Weg ③.

<a id="way-3"></a>

### 3️⃣ Über AdHoc Relay

Nutzen Sie diesen Weg, wenn sich sowohl der Remotecomputer als auch Ihr Gerät hinter einem NAT befinden und niemand einen Port
weiterleiten kann. Kein Gerät braucht eine öffentliche Adresse oder einen weitergeleiteten Port. Beide müssen nur ein Relay
erreichen: einen OpenWrt-Router oder einen Linux-Server mit [installiertem AdHoc Relay](https://github.com/AdHoc-Protocol/AdHocRelay#install).
Das Relay bringt die beiden Geräte zusammen.

**Was Sie brauchen: einen Relay-Code.** Der Besitzer des Relays gibt dem Benutzer des Remotecomputers einen Code mit allem, was
das Programm braucht:

- das Kennwort des Relays oder einen Schlüssel,
- die Adresse des Relays,
- den Anfrageport des Relays.

Zum Beispiel `Tr7kQ2xZp4Lm9sWd👉router.example.org:40000👉`. Auf dem Router kopiert die Seite von AdHoc Relay den Code: **Ports**,
dann **Copy**. Auf einem Linux-Computer gibt `sudo adhoc-relay lines` ihn aus.

Das Programm akzeptiert jeden [Code von AdHoc Relay](https://github.com/AdHoc-Protocol/AdHocRelay#the-lines). Die erste Form ist
**① Ein Port, der bei jedem Start vergeben wird**, für ein Relay, dessen Adresse sich nicht ändert:

```text
Tr7kQ2xZp4Lm9sWd👉router.example.org:40000👉
```

Mit diesem Code bindet das Programm bei jedem Start einen Port mit dem Kennwort. Dadurch ist der Verbindungscode, den es Ihnen
sendet, `router.example.org:41933/…`, bei jedem Start ein anderer.

**Ein dynamischer Port oder ein fester Port.** Das Relay gibt dem Programm seinen Treffpunkt-Port auf eine von zwei Arten:

- **Ein dynamischer Port**: Der Relay-Code enthält das Kennwort des Relays. Das Programm erhält bei jedem Start einen neuen Port,
  sodass der Benutzer des Remotecomputers Ihnen jedes Mal einen neuen Verbindungscode sendet.
- **Ein fester Port**: Der Relay-Code enthält den Schlüssel eines [festen Ports](https://github.com/AdHoc-Protocol/AdHocRelay#fixed-ports),
  den der Besitzer des Relays vergibt. Das Programm erhält bei jedem Start denselben Port, sodass der Verbindungscode gleich
  bleibt. Sie verbinden sich immer wieder mit diesem Port und erreichen stets denselben Computer.

✅ Nutzen Sie einen festen Port mit dem [von Windows als Dienst gestarteten](#start-with-windows) Programm. Dann können Sie den
Remotecomputer neu starten und sich erneut verbinden, ohne dass jemand dort ist. Nach dem Neustart startet der Dienst das
Programm, und der Verbindungscode ist derselbe.

<details>
<summary>Weitere Formen des Relay-Codes und seine Regeln</summary>

**② Ein [fester Port](https://github.com/AdHoc-Protocol/AdHocRelay#fixed-ports)**, dieselbe Form mit dem Schlüssel dieses Ports:

```text
Fx2pL8wNq7Rk3mZa👉router.example.org:40000👉
```

Das Programm bindet mit dem Schlüssel am Anfrageport, und das Relay antwortet mit dem Port dieses Schlüssels. Dadurch haben der
Verbindungscode, den das Programm Ihnen sendet, `router.example.org:41000/…`, bei jedem Start dieselbe Adresse und denselben Port.
Der Schlüssel eines [Benutzers](https://github.com/AdHoc-Protocol/AdHocRelay#users) steht an derselben Stelle, anstelle des
Kennworts.

**③ Die Adresse des Relays [ändert sich](https://github.com/AdHoc-Protocol/AdHocRelay#a-relay-whose-address-changes)**:

```text
Tr7kQ2xZp4Lm9sWd🌐Rk8mP2qLx3Vb7NtY👉198.51.100.9:40000🌐40000👉
```

Hier steht 🌐 nach dem Kennwort anstelle von 👉. Es weist das Programm an, die Adresse des Relays zu lesen:

- Zwischen den 🌐-Zeichen: ein Leseschlüssel, 👉 und das Relay, das die Adresse speichert, mit seinem Port. Sie können dort auch
  den Code einfügen, den das Relay einer festen Adresse für dieses Relay vergeben hat, so wie er ist:
  `✏️Wk3vB9xQm5Tz2Lpe👀Rk8mP2qLx3Vb7NtY👉198.51.100.9:40000`. Das Programm speichert den Leseschlüssel und das Relay und lässt den
  Schreibschlüssel weg.
- Nach dem letzten 🌐: der Anfrageport des Relays, 40000.

💡 Wenn Sie das Relay nur über seine Adresse angeben, zeigt das Programm diese Form einmal unter dem Verbindungscode, den es Ihnen
sendet, mit eingetragenem Anfrageport.

Das Programm liest die Adresse bei 198.51.100.9, Port 40000. Es liest die Adresse alle 30 Sekunden erneut und folgt ihr. Nennt
der Code mehrere Relays, die die Adresse speichern, jedes zwischen seinen 🌐-Zeichen, fragt das Programm sie der Reihe nach.

Der Verbindungscode, den es Ihnen sendet, ändert sich nicht, wenn sich die Adresse ändert:

```text
🌐Rk8mP2qLx3Vb7NtY👉198.51.100.9:40000🌐41933👉/K7QM2XHP9RTA4WZD8CNE-24NDRCK9
```

Bei jedem Verbinden liest die Seite die Adresse bei 198.51.100.9 über HTTP und verbindet sich dann mit ihr an Port 41933. Dafür
muss das Relay, das die Adresse speichert, über HTTP antworten: auf diesem Relay **Settings > Ports > Reads over HTTP**
([Ein Lesen aus einem Browser](https://github.com/AdHoc-Protocol/AdHocRelay#a-read-from-a-browser)). Das ist standardmäßig
ausgeschaltet. Das Programm liest einmal über HTTP, bevor es den Verbindungscode zeigt. Antwortet kein Relay, lautet der
Verbindungscode `<its address now>:41933/…`, und ein neuer Verbindungscode kommt, wenn sich die Adresse ändert. Das Programm sagt
Ihnen, wie Sie einen einzigen Verbindungscode behalten.

Mit dem Schlüssel eines festen Ports anstelle des Kennworts ist der Port im Verbindungscode bei jedem Start 41000.

✗ Eine Seite, die über HTTPS kommt, kann nicht über HTTP lesen. Für eine solche Seite zeigt das Programm einen zweiten
Verbindungscode mit der aktuellen Adresse.

**Die Regeln des Relay-Codes.** Der Relay-Code hat für jedes Programm, das ihn akzeptiert, dieselbe Form: dieses Programm, die
Serverskripte von AdHoc Relay und jedes andere Programm. Jedes Programm liest den Code auf dieselbe Weise:

- Ein Kennwort oder ein Schlüssel besteht aus 16 Buchstaben und Ziffern.
- Das Relay ist ein Name oder eine IPv4-Adresse.
- Ein Port ist 1…65535, ohne führende Nullen. Nennt der Code keinen Port, ist der Port 40000.
- Sie können das 👉 am Ende weglassen.
- Sie können 👉 und 🌐 als `>` und `@` eingeben, so wie die Fälle von `lines.tsv` geschrieben sind. Das Programm speichert und
  zeigt die Emoji.

Alle Fälle stehen in [`docs/lines.tsv` von AdHoc Relay](https://github.com/AdHoc-Protocol/AdHocRelay/blob/main/docs/lines.tsv).
`host/src/lines.tsv` ist eine Kopie dieser Datei, und das Programm liest jeden Fall so, wie die Datei es sagt. Das Treffen selbst
kommt aus der Laufzeit von AdHoc, mit der das Protokoll erzeugt wird (`host/protocol/lib/network/TCP/relay.rs`). Für dieselben
Schlüssel sendet das Programm dem Relay dieselben Bytes, wie sie [`docs/vectors.tsv`](https://github.com/AdHoc-Protocol/AdHocRelay/blob/main/docs/vectors.tsv)
zeigt.

</details>

**Die Schritte:**

1. **Der Benutzer des Remotecomputers** startet `adhoc-remotedesk` und drückt **3**.
2. Das Programm fragt, wohin das Relay führt. **Der Benutzer des Remotecomputers** drückt **1**, AdHoc RemoteDesk. Für **2**
   (Remotedesktop von Windows) und **3** (ein anderer Port) siehe [Das Relay für andere Server](#relay).
3. Beim ersten Mal fragt das Programm nach dem Relay. **Der Benutzer des Remotecomputers** fügt den Relay-Code ein, so wie ihn
   sein Besitzer gegeben hat.
4. **Das Programm** zeigt einen Verbindungscode für Sie, legt ihn in die Zwischenablage und wartet sofort auf Sie.
5. **Der Benutzer des Remotecomputers** sendet Ihnen den Verbindungscode, mit dem Token darin, per Chat oder E-Mail.
6. **Sie** drücken auf der Seite **3** und fügen den ganzen Verbindungscode, so wie er kam, in das Feld auf ihrem Pfeil ein. Die
   Seite verbindet sich.

Nachdem der Benutzer des Remotecomputers in Schritt 3 den Relay-Code eingefügt hat, fragt das Programm nichts mehr. Das Programm
merkt sich den Code, sodass beim nächsten Mal **Enter** genügt. In Schritt 4 zeigt das Programm Folgendes:

```text
 📨 Send this line to whoever connects:
    ╭──────────────────────────────────────────────────────────╮
    │  router.example.org:41933/K7QM2XHP9RTA4WZD8CNE-24NDRCK9  │
    ╰──────────────────────────────────────────────────────────╯
 📋 It is in your clipboard already: just paste it into a message.

 👀 Waiting for whoever connects…
```

Während sich die Seite verbindet, zeichnet sie den Pfad der Verbindung: über das Internet hinauf zum Relay und wieder hinunter zum
Remotecomputer:

![Weg 3 auf der Seite: Der Verbindungscode geht über das Internet hinauf zum Relay und wieder hinunter zum Remotecomputer](../page-3-connecting.svg)

**Wohin die Daten gehen.** Zuerst treffen sich die Seite und das Programm am Relay. Die Daten passieren das Relay in seinem
Kernel, wie bei einem weitergeleiteten Port. Dann versuchen die Seite und das Programm, sich direkt am Relay vorbei zu treffen.
Sie tun es wie auf [Weg ④](#way-4), senden aber ihre beiden Verbindungscodes in der verschlüsselten Sitzung, sodass niemand
Verbindungscodes von Hand sendet:

- Treffen sie sich, wechselt die Sitzung auf den direkten Weg, und das Relay trägt nichts mehr.
- Können sie sich nicht treffen, zum Beispiel hinter zwei symmetrischen NATs, bleibt die Sitzung auf dem Relay.
- Sind 2 Treffen dieser Seite oder 8 Treffen aller Seiten unterwegs, startet das Programm kein neues, und die Sitzung bleibt auf dem
  Relay.
- Bricht der direkte Weg ab, verbindet sich die Seite erneut über das Relay und versucht den direkten Weg noch einmal.
- Solange die Sitzung auf dem direkten Weg ist, können Zeiger und Ton als Datagramme gehen: siehe [Der
  Datagramm-Kanal](#way-4-datagrams).

Die Leiste der Seite zeigt den aktuellen Weg: **Direkt** oder **Über das Relay**.

✅ Der Benutzer des Remotecomputers sendet den Verbindungscode in einer privaten Nachricht, denn wer den Verbindungscode hat,
kann das Token darin ausprobieren.

**Weitere Arten, das Relay anzugeben.** Der Benutzer des Remotecomputers kann auch nur die Adresse des Relays eingeben. Dann
fragt das Programm nach dem Kennwort oder dem Schlüssel (16 Zeichen). Von einer Konsole oder einem Skript aus verwenden Sie
diesen Befehl:

```text
adhoc-remotedesk --relay 'Tr7kQ2xZp4Lm9sWd👉router.example.org:40000👉'
```

Setzen Sie den Relay-Code in Anführungszeichen. Ohne Anführungszeichen ist ein `>`, das für 👉 eingegeben wurde, eine Umleitung der
Shell. Verwenden Sie einfache Anführungszeichen in PowerShell und in den Shells von Linux und macOS und doppelte in `cmd`.

Fügen Sie auf dem Smartphone den Relay-Code in das Relay-Feld ein. Die App verschiebt das Kennwort oder den Schlüssel in ihr
eigenes Feld.

**Wie lange der Verbindungscode funktioniert.** Der Verbindungscode funktioniert, solange das Programm läuft: Tage oder Wochen,
auch wenn niemand am Remotecomputer ist. Nach seinem Start braucht das Programm nichts mehr, und niemand muss dort etwas drücken.

Solange das Programm wartet, hält es einen Port am Relay (es bindet den Port) und hält den Port mit Anklopfen (kleinen Paketen)
offen. Nach jedem Treffen klopft das Programm sofort wieder an und wartet am selben Port. Bricht die Verbindung ab, wählt die
Seite denselben Verbindungscode erneut an und trifft dort den Remotecomputer. Ein zweiter Betrachter nutzt denselben
Verbindungscode ebenfalls.

Diese Dinge beenden den Verbindungscode oder geben einen neuen:

- **Das Programm hält an, oder der Remotecomputer geht in den Energiesparmodus.** Das Relay hält den Port nach dem letzten
  Anklopfen noch eine Minute (die Einstellung Hold von AdHoc Relay, `wait`). Dann gibt es den Port an andere. Das Programm hält
  den Computer selbst vom Energiesparmodus ab, aber ein von Hand ausgelöster Energiesparmodus oder ein geschlossener Deckel
  versetzt ihn weiterhin in den Energiesparmodus.
- **Das Relay startet neu, oder sein Kennwort ändert sich.** Das Programm bindet von selbst erneut, mit derselben ID (8
  Zufallsbytes, die es bei seinem Start wählt). Hat das Relay den Port zwischenzeitlich nicht an jemand anderen vergeben, bleibt
  der Verbindungscode. Hat es das getan, gibt das Programm einen neuen Verbindungscode aus.
- **Das Programm startet erneut.** Ein neuer Start erhält einen neuen Port und damit einen neuen Verbindungscode. Startet das
  Programm aber erneut als Administrator, bindet es mit derselben ID und behält den Port und den Verbindungscode. Bei einem festen
  Port bleibt der Verbindungscode auch bei einem neuen Start.

Gibt das Programm einen neuen Verbindungscode aus, legt es ihn auch in die Zwischenablage. Der Benutzer des Remotecomputers sendet
Ihnen den neuen Verbindungscode erneut.

<details>
<summary>Wenn das Programm von selbst erneut bindet</summary>

Diese Änderungen beenden den Verbindungscode nicht, weil das Programm mit derselben ID erneut bindet:

- **Die Adresse des Relays ändert sich**, und der Relay-Code liest die Adresse. Das Programm liest die Adresse alle 30 Sekunden
  erneut, bindet an der neuen Adresse mit derselben ID und erhält dort denselben Port. Der Verbindungscode mit 🌐 bleibt gleich:
  Die Seite liest die neue Adresse von selbst. Ein Verbindungscode, der die Adresse enthält, ändert sich: Das Programm gibt den
  neuen Verbindungscode aus und legt ihn erneut in die Zwischenablage, und der Benutzer des Remotecomputers sendet ihn Ihnen
  erneut.
- **Die Adresse des Remotecomputers ändert sich.** Das Relay lehnt ein Anklopfen von einer Adresse ab, von der der Port nicht
  gebunden wurde. Dann bindet das Programm sofort erneut, mit derselben ID, und erhält denselben Port.
- **Ein regelmäßiges Binden.** Das Programm bindet so oft erneut, wie das Relay es sagt (standardmäßig alle 30 Minuten). Es bindet
  auch erneut, wenn der Port es dreimal hintereinander ablehnt.

</details>

<details>
<summary>Wie das Treffen abläuft, Schritt für Schritt</summary>

| Schritt | Wer | Was geschieht |
|:--|:--|:--|
| | Der Benutzer des Remotecomputers | Startet `adhoc-remotedesk` und drückt **3**. Beim ersten Mal fügt er den Relay-Code ein: das Relay, sein Kennwort und seine Adresse in einem Code |
| ① | Das Programm | Bindet einen Port am Anfrageport des Relays. Es sendet die ID seines Schlüssels, seine eigene ID (8 Zufallsbytes dieses Starts) und 8 Bytes HMAC. Der Schlüssel bildet den HMAC der beiden IDs und der Adresse, unter der das Relay das Programm sieht.<br>Der Schlüssel selbst wird nie gesendet.<br>Das Relay antwortet mit einem Port, den niemand sonst hält (`41933` im Verbindungscode), vergeben an diese ID. Oder es antwortet mit dem festen Port des Schlüssels.<br>Die Antwort sagt auch, wie oft anzuklopfen ist, wie lange ein Verbindungsversuch dauert und wie oft erneut zu binden ist. Der Schlüssel signiert die Antwort, und das Programm akzeptiert keine Antwort ohne diese Signatur |
| ② | Das Programm | Gibt den Verbindungscode aus und legt ihn in die Zwischenablage |
| ③ | Das Programm | Klopft alle 20 Sekunden am Port an, auch während es sich verbindet. Ein Anklopfen sind 16 Bytes HMAC aus der ID, dem Port und der Adresse, bei jedem Binden neu gebildet.<br>Von da an wählt das Programm den Port an: ein Versuch von bis zu 31 Sekunden nach dem anderen.<br>Es wählt und klopft von einem Quellport aus, zu den Zeiten, die das Relay vorgab. Weil das Programm nach außen wählt, lässt sein eigenes NAT die Antwort herein.<br>Nur die Adresse, die angeklopft hat, kann am Port warten (von diesem Quellport aus, wenn ihr NAT den Port behält). Ein Fremder, der den Port findet, oder ein Betrachter hinter demselben NAT nimmt nie den Platz des Programms ein |
| ④ | Der Benutzer des Remotecomputers | Sendet Ihnen den Verbindungscode, mit dem Token darin, per Chat oder E-Mail |
| ⑤ | Sie | Drücken auf der Seite **3** und fügen den ganzen Verbindungscode, so wie er kam, in das Feld auf ihrem Pfeil ein. Die Seite verbindet sich |
| ⑥ | Das Relay | Fügt die beiden Versuche in seinem Kernel zu einer Verbindung zusammen. Von da an reicht es die Daten wie ein weitergeleiteter Port weiter |
| ⑦ | Die Seite und das Programm | Prüfen den Schlüssel und das Token und zeigen dann den Bildschirm: siehe [Beim Verbinden](#when-you-connect). Das Relay liest nichts, weil die Daten zwischen der Seite und dem Programm verschlüsselt sind |
| ⑧ | Die Seite und das Programm | Senden einander ihre WebRTC-Verbindungscodes in der Sitzung und versuchen, sich direkt zu treffen. Treffen sie sich, meldet sich die Seite auf dem direkten Weg erneut an und verlässt das Relay. Treffen sie sich nicht, bleibt die Sitzung auf dem Relay |

Die [README von AdHoc Relay](https://github.com/AdHoc-Protocol/AdHocRelay#how-it-works) zeigt, wie das Relay die Verbindung durch
beide NATs lässt.

</details>

<details>
<summary>Warum AdHoc Relay und nicht ein TURN-Server oder ein VPN</summary>

| | Ein TURN-Server oder ein VPN | AdHoc Relay |
|:--|:--|:--|
| Weitergeleitete Ports bei den Beteiligten | Keine | Keine |
| Das Video auf seinem Weg | Ein Programm in der Mitte empfängt es und sendet es erneut | Der Kernel des Relays reicht es durch, wie ein weitergeleiteter Port. Kein Programm steht dazwischen |
| Last in der Mitte | Hoch: jedes Byte | Wie bei einem weitergeleiteten Port: ein Eintrag pro Verbindung, und nichts wird kopiert. Ein schwacher Router trägt viele Verbindungen |
| Was die Mitte braucht | Einen Server, der für den Datenverkehr ausgelegt ist | Einen kleinen Linux-Server oder den OpenWrt-Router eines Zuhauses mit einer öffentlichen Adresse |
| Geschwindigkeit | Das Programm des Relays kann der langsamste Teil sein | Nur das Netzwerk zum Relay und von ihm zählt. Nichts wartet auf ein Programm |

</details>

<a id="relay"></a>

#### Das Relay für andere Server

Das Relay kann anstelle von AdHoc RemoteDesk auch zu einem anderen Server auf dem Remotecomputer oder in seinem Netzwerk führen.
Zum Beispiel zum Remotedesktop von Windows, zu SSH oder zu einem VNC-Server. Sie verbinden sich mit dem eigenen Programm dieses
Servers, nicht mit der Seite. Auf dem Remotecomputer verbindet `adhoc-remotedesk` nur, wer über das Relay kommt, mit diesem
Server und reicht die Bytes unverändert weiter. Die Seite, das Token und der Schlüssel von AdHoc RemoteDesk spielen dabei keine
Rolle: Dieser Server selbst prüft, wer kommt.

Nachdem der Benutzer des Remotecomputers **3** gedrückt hat, fragt das Programm, wohin das Relay führt:

```text
 🤝 Use AdHoc Relay as the way to:
    1  🖥️  AdHoc RemoteDesk           the page of AdHoc RemoteDesk, as on the other ways
    2  🪟  Windows Remote Desktop     Remote Desktop Connection ( mstsc ): a long, strong password on the account is a must
    3  🔌  Another port               of this computer or of its network: you type which
```

| Drücken | Es führt zu | Sie verbinden sich mit |
|:--|:--|:--|
| **1** | AdHoc RemoteDesk | Der Seite, wie oben |
| **2** | Remotedesktop von Windows, am Port 3389 des Remotecomputers | **Remotedesktopverbindung** (`mstsc`) auf Ihrem Computer.<br>Geben Sie als **Computer** den Verbindungscode ein, den das Programm zeigt, `router.example.org:41933` |
| **3** | Dem Port, den der Benutzer des Remotecomputers eingibt:<br>`22` auf dem Remotecomputer oder `192.168.1.5:5900` in seinem Netzwerk | Dem Programm dieses Servers:<br>`ssh -p 41933 router.example.org` oder einem VNC-Viewer unter `router.example.org:41933` |

Von einer Konsole oder einem Skript aus fügen Sie `--forward` hinzu:

```text
adhoc-remotedesk --relay 'Tr7kQ2xZp4Lm9sWd👉router.example.org:40000👉' --forward 3389
```

Das Programm zeigt dann den Verbindungscode ohne Token, `router.example.org:41933`, und wartet, wie auf Weg ③. Nach jeder
Verbindung wartet es am selben Port erneut, auf die nächste Verbindung oder auf dieselbe nach einer Unterbrechung.

Das Programm verbindet höchstens 64 Verbindungen gleichzeitig mit diesem Server. Es schließt eine Verbindung, die kommt, wenn schon
64 verbunden sind, und eine Verbindung, in der in den ersten 60 Sekunden in keiner Richtung ein Byte geht.

Mit `adhoc-remotedesk` laufen die Daten dieser Server immer über das Relay. Die Skripte von AdHoc Relay treffen sich direkt, wenn
beide es können: [AdHoc Relay Server](https://github.com/AdHoc-Protocol/AdHocRelay#any-port-of-the-server) auf dem Remotecomputer
und [AdHoc Relay Client](https://github.com/AdHoc-Protocol/AdHocRelay#adhoc-relay-client) auf Ihrem, mit demselben Token.

✅ Für **2** muss der Remotedesktop eingeschaltet sein: Windows Pro oder höher, **Einstellungen > System > Remotedesktop**. Windows
Home hat keinen Remotedesktop: Nutzen Sie **1**. Antwortet am Port 3389 nichts, sagt das Programm das bei seinem Start.

✅ Das Konto, mit dem Sie sich anmelden, muss ein Kennwort haben, denn der Remotedesktop lässt kein Konto ohne Kennwort herein.
Machen Sie es lang: siehe die Warnung unten.

✅ Der Remotecomputer bleibt eingeschaltet und wach, solange Sie sich verbinden dürfen. Ein schlafender Computer lässt niemanden
herein.

> [!WARNING]
> Geben Sie dem Windows-Konto ein langes Kennwort, bevor Sie **2** nutzen. Der Treffpunkt-Port ist die ganze Zeit offen, in der das
> Programm wartet, und die Remotedesktopverbindung kann nicht anklopfen. Wer diesen Port wählt, erreicht also die Windows-Anmeldung,
> wie bei einem am Router weitergeleiteten Port 3389. Rechnen Sie mit Raten. Programme im Internet probieren jeden Port jeder
> Adresse. Antwortet ein Port als Remotedesktop, probieren diese Programme Namen und Kennwörter, Tausende, Tag und Nacht. Das
> Kennwort ist alles, was sie aufhält:
>
> - Verwenden Sie ein eigenes langes Kennwort für das Konto: 16 Zeichen oder mehr oder vier bis fünf zufällige Wörter. Verwenden Sie
>   es nirgendwo sonst.
> - Melden Sie sich nicht mit einem Konto namens Administrator, admin oder user an. Diese Namen werden zuerst geraten.
> - Halten Sie den Verbindungscode privat und beenden Sie das Programm, wenn ihn niemand braucht.

AdHoc Relay sperrt außerdem eine Adresse mit mehr als 5 kurzen Verbindungen (abgelehnte Kennwörter) an diesem Port
([Schutz vor Raten](https://github.com/AdHoc-Protocol/AdHocRelay#guard-against-guessing)). Aber das Kennwort bleibt die erste
Verteidigung.

<a id="way-4"></a>

### 4️⃣ Direkt

Nutzen Sie diesen Weg, wenn beide Computer hinter einem NAT stehen und Sie kein Relay haben. Die Seite und das Programm verbinden
sich direkt, ohne dass jemand dazwischen steht. Sie installieren nichts, leiten keinen Port weiter und mieten nichts.

**Auf dem Remotecomputer** starten Sie das Programm und drücken **4**. Von einer Konsole oder einem Skript aus verwenden Sie
diesen Befehl:

```text
adhoc-remotedesk --direct
```

Wie viele Verbindungscodes Sie austauschen, hängt vom Router des Remotecomputers ab:

| Der Router des Remotecomputers | Verbindungscodes | |
|:--|:--|:--|
| Öffnet einen Port zum Programm, wenn das Programm darum bittet, und hat eine öffentliche Adresse | Einer: `address:port/token`, wie auf Weg ② | [Ein Verbindungscode](#way-4-one) |
| Öffnet keinen Port oder hat keine eigene öffentliche Adresse | Zwei: `rd1o.…` geht an den Benutzer des Remotecomputers, `rd1a.…` kommt zurück | [Zwei Verbindungscodes](#way-4-two) |

Das Programm findet das wenige Sekunden nach seinem Start von selbst heraus und sagt, welcher Fall es ist.

<a id="way-4-one"></a>

#### Ein Verbindungscode: Der Router öffnet einen Port

Das Programm bittet seinen Router, Port 8765 an das Programm weiterzuleiten. Das ist die Portweiterleitung von Weg ②, aber das
Programm erledigt sie, nicht ein Mensch. Router nehmen solche Anfragen in drei Protokollen an, und das Programm spricht alle:
UPnP (die meisten Router für zu Hause sprechen es), NAT-PMP und PCP. In denselben Protokollen fragt das Programm auch nach UDP
auf derselben Portnummer.

Dann prüft das Programm, ob die Adresse des Routers öffentlich ist, ohne ein NAT des Anbieters vor dem Router. Hat der Router den
Port geöffnet und ist seine Adresse öffentlich, zeigt das Programm den Verbindungscode von Weg ②:

```text
 📨 Send this line to whoever connects:
    ╭──────────────────────────────────────────────────╮
    │  203.0.113.7:8765/K7QM2XHP9RTA4WZD8CNE-24NDRCK9  │
    ╰──────────────────────────────────────────────────╯
 📋 It is in your clipboard already: just paste it into a message.

 🔁 If that line does not connect: paste here the line from the page ( rd1o.… ), then Enter
```

1. **Der Benutzer des Remotecomputers** sendet Ihnen diesen Verbindungscode. Das Programm hat ihn schon in die Zwischenablage
   gelegt, mit dem Token darin.
2. **Sie** drücken auf der Seite **2**, weil dies ein Verbindungscode von Weg ② ist, und fügen den Verbindungscode dort ein. Die
   Seite verbindet sich.

Von hier an ist alles wie auf Weg ②. Nutzen Sie für diesen Verbindungscode nicht **4**: Bei **4** erscheint das Antwortfeld erst,
nachdem die Seite ihren eigenen Verbindungscode erstellt hat.

Der Router hält den Port eine Stunde lang, und solange das Programm läuft, fragt es alle halbe Stunde erneut nach dem Port:

- Schließen Sie das Programm (mit **Strg+C** oder über sein Fenster), schließt das Programm den Port.
- Hält das Programm an, ohne den Port zu schließen, gibt der Router den Port innerhalb der Stunde frei.
- Ein Router, der Ports nur dauerhaft hält, behält den Port, bis der Router neu startet.
- Gibt der Router nach einem Neustart einen anderen Port, gibt das Programm den neuen Verbindungscode aus.

✅ Wenn Windows fragt, ob `adhoc-remotedesk` Verbindungen empfangen darf, erlaubt der Benutzer des Remotecomputers es, auch für
öffentliche Netzwerke.

✅ Ein Router, der nicht antwortet, hat UPnP ausgeschaltet. Seine Webseite (meist `http://192.168.1.1`) hat einen Schalter für UPnP,
oft unter Erweitert oder NAT. Oder nutzen Sie die zwei Verbindungscodes, die kein UPnP brauchen.

❌ Aus demselben Netzwerk verbindet der Internet-Verbindungscode vielleicht nicht, weil viele Router ihre eigene Adresse nicht nach
innen zurückreichen. Auf Weg ④ gibt das Programm keinen Verbindungscode für dieses Netzwerk aus, wartet aber auch auf Weg ①.
Drücken Sie im selben Netzwerk daher auf der Seite **1**. Fügen Sie dann den Internet-Verbindungscode mit zwei Änderungen ein:
die Adresse des Remotecomputers in diesem Netzwerk und Port 8765. Behalten Sie den Teil nach `/` unverändert, zum Beispiel
`192.168.1.20:8765/K7QM2XHP9RTA4WZD8CNE-24NDRCK9`. [Weg ①](#way-1) zeigt, wie Sie diese Adresse finden.

Öffnet der Router keinen Port oder ist seine eigene Adresse nicht öffentlich (ein NAT des Anbieters liegt davor), nutzen Sie die
zwei Verbindungscodes.

<a id="way-4-two"></a>

#### Zwei Verbindungscodes: Die Seite und das Programm treffen sich über WebRTC

Die Seite und das Programm treffen sich über WebRTC, wie ein Videoanruf in einem Browser. Der Browser hat WebRTC eingebaut, und
das Programm hat sein eigenes. Beide fragen öffentliche, kostenlose STUN-Server nach der Adresse, unter der das Internet sie sieht.
Ein STUN-Server sagt einem Computer nur diese Adresse. Der Bildschirm und die Eingabe gehen direkt zwischen der Seite und dem
Programm.

Sie und der Benutzer des Remotecomputers tauschen von Hand zwei kurze Verbindungscodes über einen beliebigen Messenger aus:

- Der Verbindungscode der Seite `rd1o.…` geht von Ihnen an den Benutzer des Remotecomputers.
- Die Antwort des Programms `rd1a.…` kommt mit dem Token darin zu Ihnen zurück.

1. **Der Benutzer des Remotecomputers** startet `adhoc-remotedesk` und drückt **4**. Das Programm fragt seine 11 STUN-Server und
   wartet auf den Verbindungscode der Seite. Hat der Router keinen Port geöffnet, zeigt das Programm Folgendes:

   ```text
    📥 Paste here the line from the page ( rd1o.… ), then Enter
    💡 On the page: 4, then Make the line - it goes into the clipboard there
   ```

2. **Sie** drücken auf der Seite **4** und dann auf Pfeil ① auf **Code erstellen**. Der Browser fragt die vier STUN-Server der Seite
   nach der Adresse Ihres Geräts. Im Bild erhält jeder Server ein ✓ oder wird blass mit ✕.
3. **Sie** senden den Verbindungscode der Seite `rd1o.…` per Chat oder E-Mail an den Benutzer des Remotecomputers. Die Seite hat
   den Verbindungscode schon in die Zwischenablage gelegt. Lässt der Browser die Seite nicht an die Zwischenablage, drücken Sie
   **In Zwischenablage kopieren**.

   Die Seite zeigt dann, welche STUN-Server geantwortet haben, Ihren Verbindungscode auf dem Weg zum Benutzer des Remotecomputers
   und das Warten auf die Antwort:

   ![Weg 4 auf der Seite: Die STUN-Server haben geantwortet, die Seite hat ihren Verbindungscode gesendet, und die Seite wartet auf die Antwort](../page-4-waiting.svg)

4. **Der Benutzer des Remotecomputers** fügt Ihren Verbindungscode in das Fenster des Programms ein und drückt **Enter**. Das
   Programm fragt die STUN-Server, die bei seinem Start geantwortet haben. Dann gibt es seine Antwort `rd1a.…` mit dem Token darin
   aus und legt die Antwort in die Zwischenablage.

   Von da an sendet das Programm jede Sekunde ein kurzes Paket an die Adressen der Seite. Dadurch öffnet sich das NAT des
   Remotecomputers für diese Adressen und lässt die Seite herein.
5. **Der Benutzer des Remotecomputers** sendet Ihnen die Antwort aus der Zwischenablage in einer privaten Nachricht zurück. Tun Sie
   das innerhalb von 15 Minuten, denn so lange wartet das Programm auf die Seite.
6. **Sie** fügen die Antwort auf Pfeil ② auf derselben Seite ein. Die Seite verbindet sich und wartet eine Minute auf das Treffen.
   Eine neu geladene Seite vergisst, zu welchem Verbindungscode die Antwort gehört.
7. **Die Seite und das Programm** treffen sich. Dann prüft die Seite den Schlüssel, sendet das Token und zeigt den Bildschirm
   (siehe [Beim Verbinden](#when-you-connect)).

   Für das Treffen probiert ICE die Adressen aus beiden Verbindungscodes Paar für Paar und findet einen Weg durch beide NATs.
   DTLS verschlüsselt diesen Weg, und ein Datenkanal öffnet sich.

Das Fenster des Programms zeigt die Antwort und dann das Treffen:

```text
 ✅ The answer is ready
 📨 Send this line to whoever connects:
    ╭───────────────────╮
    │  rd1a.ERBmeVBk…   │
    ╰───────────────────╯
 📋 It is in your clipboard already: just paste it into a message.

 🤝 Met the page: straight, through both routers
```

Auf der Seite ist die Verbindung aktiv. Die Seite und das Programm haben sich direkt, durch beide Router, getroffen, und der
Remotecomputer hat Sie hereingelassen:

![Weg 4 auf der Seite: Die Seite und das Programm haben sich direkt durch beide Router getroffen, und die Verbindung ist aktiv](../page-4-alive.svg)

Jedes Paar von Verbindungscodes dient einer Verbindung. Ein zweiter Betrachter, oder derselbe Betrachter nach einem
Verbindungsabbruch, erstellt auf der Seite einen neuen Verbindungscode und sendet ihn. Das Programm liest Verbindungscodes in
seinem Fenster, solange es läuft, und jeder Verbindungscode erhält seine eigene Antwort und sein eigenes Treffen.

Ein kurzer Netzwerkausfall beendet die Sitzung nicht, zum Beispiel ein Wechsel von WLAN zu mobilen Daten. Das Programm wartet bis
zu 20 Sekunden auf die Seite, und die Seite wartet 15 Sekunden auf das Programm. Hört das Programm die Seite wieder, von ihrer
neuen Adresse aus, geht die Sitzung weiter. Der Datenkanal ist für lange Strecken eingestellt: Er hält mehr Daten unterwegs, bevor
die Seite sie bestätigt.

Die zwei Verbindungscodes funktionieren auch in einem Netzwerk, weil die Antwort die Adresse des Remotecomputers in diesem
Netzwerk trägt. Aber Weg ① ist dort einfacher. Mit `--direct` wartet das Programm außerdem die ganze Zeit an `--listen` auf die
Wege ① und ②. Es gibt deren Verbindungscodes aus, wenn sein Router einen Port geöffnet hat.

✅ Der Benutzer des Remotecomputers sendet die Antwort in einer privaten Nachricht, denn die Antwort trägt das Token.

❌ Ein Smartphone in einem Mobilfunknetz kann sich nicht direkt mit einem Router treffen, der nur hereinlässt, was er angefragt
hat. Das Netzwerk des Smartphones gibt dem Smartphone für jede Adresse einen neuen Port. Der Router verwirft Pakete von einem Port,
an den er nicht geschrieben hat.

❌ Zwei symmetrische NATs können sich ebenfalls nicht direkt treffen.

Die Seite und das Programm wissen von beiden Seiten, bevor sie versuchen, sich zu treffen:

- Die Seite berichtet von ihrem Netzwerk, wenn sie ihren Verbindungscode erstellt.
- Das Programm berichtet von seinem Router, wenn es startet. STUN-Server, die von einer anderen ihrer Adressen antworten, zeigen
  das.
- Nachdem Sie die Antwort eingefügt haben, sagt die Seite sofort, dass sich die Seite und das Programm nicht treffen werden.

Nutzen Sie in diesen Fällen Weg ③.

<details>
<summary>Was die zwei Verbindungscodes tragen</summary>

| Verbindungscode | Erstellt von | Was darin ist | Länge |
|:--|:--|:--|:--|
| `rd1o.…` | Der Seite, wenn Sie **Code erstellen** drücken | Die Adressen, unter denen die STUN-Server Ihr Gerät gesehen haben<br>Der Name und das Kennwort der Seite für dieses Treffen<br>Der Fingerabdruck des Zertifikats der Seite | Etwa 110 Zeichen |
| `rd1a.…` | Dem Programm, wenn der Benutzer des Remotecomputers den Verbindungscode der Seite einfügt | Dasselbe für das Programm<br>Die Adresse des Programms in seinem eigenen Netzwerk und seine öffentliche IPv6-Adresse, wenn es eine hat<br>Das Token | Etwa 160 Zeichen |

Jede Adresse fügt etwa 10 Zeichen hinzu.

Der Verbindungscode der Seite trägt nicht die Adresse Ihres Geräts in seinem eigenen Netzwerk, weil der Browser diese Adresse
verbirgt. Jeder Verbindungscode enthält bis zu einige Adressen. Die STUN-Server können einen Computer unter mehreren Adressen
sehen, wenn sein Datenverkehr auf mehreren Wegen nach außen geht (zum Beispiel ein VPN für einige Seiten). Die Seite und das
Programm probieren jede Adresse.

</details>

<details>
<summary>Die STUN-Server</summary>

Nicht jeder STUN-Server ist von überall erreichbar. Google ist auf dem chinesischen Festland gesperrt, und ein Server in China kann
im Ausland langsam oder nicht verfügbar sein. Aus diesem Grund fragen die Seite und das Programm jeweils mehrere Server und machen
mit denen weiter, die antworten:

| Wo | Das Programm fragt | Die Seite fragt |
|:--|:--|:--|
| Auf der ganzen Welt | Google, Cloudflare, Twilio, Nextcloud, sipgate | Google, Cloudflare |
| Chinesisches Festland | Xiaomi, Bilibili, Mango TV, Douyu, Tencent | Xiaomi |
| Hongkong | Amazon (Region ap-east-1) | Amazon (Region ap-east-1) |

- Das Programm fragt bei seinem Start alle seine 11 Server und behält die, die antworten, den nächsten zuerst. Bei jedem Treffen
  fragt es nur noch diese Server. Die Adresse, die das Internet sieht, hängt vom Socket ab, und jedes Treffen hat seinen eigenen
  Socket.
- Die Seite fragt ihre vier Server jedes Mal gleichzeitig, wenn Sie **Code erstellen** drücken, und wartet höchstens 4 Sekunden
  auf sie. Die Seite hat weniger Server, weil ein Browser ab fünf Servern seine Suche verlangsamt.

</details>

<a id="way-4-datagrams"></a>

#### Der Datagramm-Kanal: Zeiger und Ton

Nutzt die Sitzung den direkten Weg, öffnen die Seite und das Programm einen zweiten Datenkanal. Dieser Kanal trägt Datagramme. Ein
Datagramm ist ein einzelnes Paket, das das Netz nicht erneut sendet, wenn es verloren geht. Der Kanal nutzt dieselbe Verbindung
wie die Sitzung, also öffnet er keinen Port.

**Wo er funktioniert**

- Er funktioniert auf Weg ④ und auf Weg ③, nachdem die Sitzung auf den direkten Weg gewechselt ist.
- Er funktioniert nicht über das Relay und nicht auf Weg ① und Weg ②. Dort gehen alle Daten über den Datenstrom.
- Der Browser der Seite muss WebRTC-Datenkanäle unterstützen. Die Seite und das Programm müssen von derselben Version sein.

**Was er trägt.** Der Kanal trägt nur Daten, die ein späterer Wert ersetzt:

- die Position Ihres Zeigers, von der Seite zum Remotecomputer,
- die Position des Zeigers des Remotecomputers, vom Remotecomputer zur Seite,
- den Ton des Remotecomputers, vom Remotecomputer zur Seite,
- Ihr Mikrofon, von der Seite zum Remotecomputer.

Alles andere bleibt auf dem Datenstrom: die Maustasten und das Mausrad, die Tasten, der Text, die Toucheingabe, das Video, die
Zwischenablage und die Dateien. Die Videoqualität ändert sich nicht. Das Protokoll der Dateiaktivität ändert sich nicht.

**Wie er hilft.** Auf einer Verbindung, die Pakete verliert, hält ein verlorenes Paket auf dem Datenstrom alle Daten auf, die ihm
folgen. Auf dem Datagramm-Kanal hält ein verlorenes Paket nichts auf. Zeiger und Ton bleiben aktuell. Geht ein Tonpaket verloren,
ergänzen die Seite und das Programm den Ton dieses Pakets, sodass der Ton nicht knackt. Auf einer Verbindung, die keine Pakete
verliert, ändert der Kanal fast nichts.

**Sicherheit**

- Der Kanal liegt in derselben verschlüsselten Verbindung wie der Datenstrom. Bevor der Kanal sich öffnet, prüft der direkte Weg
  den Schlüssel jeder Seite.
- Das Programm nimmt Datagramme nur von dem Betrachter an, der sich mit dem Token angemeldet hat.
- Das Programm nimmt Zeiger und Mikrofon nur von dem Betrachter an, der den Computer steuert. `--deny input` und
  `--deny microphone` gelten für Datagramme genauso wie für den Datenstrom.
- Das Programm begrenzt die Anzahl und die Größe der Datagramme eines Betrachters. Es verwirft die Datagramme über der Grenze, und
  der Datenstrom bleibt unberührt.
- Das Programm verwirft ein Datagramm, das nicht gültig ist, und die Sitzung läuft weiter.

**Wenn der Kanal nicht offen ist.** Die Sitzung läuft immer über den Datenstrom, und der Kanal ist eine Ergänzung. Ist der Kanal
nicht offen, schließt er sich, oder unterstützt die andere Seite ihn nicht, gehen Zeiger und Ton über den Datenstrom. Sie sehen
keinen Fehler.

**Was Sie sehen.** Die Statistikzeile des Bildschirms auf der Seite endet mit `Zeiger und Ton: Datagramme` oder
`Zeiger und Ton: Datenstrom`. Die Zeile zeigt dies nur, wenn die Sitzung den direkten Weg nutzt. Das Fenster des Programms zeigt
eine Zeile, wenn der Kanal sich öffnet, und eine Zeile, wenn er sich schließt:

```text
 📡 Zeiger und Ton gehen jetzt als Datagramme am Datenstrom vorbei: ein verlorenes Paket hält sie nicht mehr auf
 📡 Der Datagramm-Kanal ist geschlossen ( 1200 gesendet, 1196 empfangen, 4 verworfen ): Zeiger und Ton laufen wieder über den Datenstrom
```

**Einstellungen und Kosten.** Keine Einstellung ist nötig, und der Kanal braucht keinen Port. Der Kanal startet von selbst. Bewegt
sich der Zeiger nicht und spielt kein Ton, braucht der Kanal weder CPU noch Netz, und er hat keinen Timer. Für Zeiger und Ton
zusammen braucht er weniger als 30 KB pro Sekunde und nichts von der Bandbreite des Datenstroms.

<a id="when-you-connect"></a>

## Beim Verbinden

Auf jedem Weg geschehen dieselben Schritte. Das Bild zeigt sie der Reihe nach: Die Verbindung wird verschlüsselt, der
Remotecomputer weist seinen Schlüssel nach, die Seite sendet das Token, und der Bildschirm kommt:

![Beim Verbinden: Die Verbindung wird verschlüsselt, der Remotecomputer weist seinen Schlüssel nach, die Seite sendet das Token, und der Bildschirm kommt](../connect.svg)

Der Verbindungscode enthält eine Prüfung des Schlüssels des Remotecomputers. Die Prüfung sind die 8 Zeichen nach dem Token und
`-`, und diese Zeichen sind die ersten 40 Bit des SHA-256 des Schlüssels.

Im Handshake weist der Remotecomputer seinen Schlüssel nach, und die Seite vergleicht diesen Schlüssel mit der Prüfung, bevor
sie das Token sendet. Antwortet unter dieser Adresse ein anderer Computer, passt sein Schlüssel nicht, und er erhält kein Token.
Die Seite sagt dann `Nicht der Computer aus dem Verbindungscode`, und das Bild zeigt das am Remotecomputer.

Sie vergleichen nichts von Hand. Der Verbindungscode ist der Beweis, denn der Benutzer des Remotecomputers hat ihn Ihnen gesendet.

Geben Sie einen Verbindungscode ohne die Prüfung von Hand ein, speichert die Seite den Schlüssel, den sie unter dieser Adresse
zuerst gesehen hat. Später lehnt die Seite einen anderen Schlüssel unter dieser Adresse ab. Hat der Remotecomputer absichtlich einen
neuen Schlüssel erhalten (eine neue `host.key`), drücken Sie einmal auf **Schlüssel dieses Remotecomputers vergessen**. Ein
Verbindungscode mit der Prüfung braucht diesen Schritt nicht, denn der Verbindungscode nennt den neuen Schlüssel.

<a id="your-computers"></a>

## Ihre Computer

Die Seite speichert die Computer, mit denen Sie verbunden waren, jeden unter einem Namen, den Sie vergeben, etwa **Laptop von Mama**
oder **Büro**. Die Liste steht oben auf der Seite, über den vier Wegen. Drücken Sie auf einen Namen, um sich zu verbinden: Die
Seite nutzt den eigenen Weg und den Verbindungscode dieses Computers.

| Was | Wie |
|:--|:--|
| Einen Computer hinzufügen | Drücken Sie im Feld für den Verbindungscode auf **📷 Scannen** und richten Sie das Smartphone auf den QR-Code im Fenster des Programms.<br>Die Seite fragt **Welcher Computer ist das?**. Geben Sie einen neuen Namen ein oder drücken Sie auf einen vorhandenen.<br>Hat der Verbindungscode eine Adresse, die schon in der Liste steht, bietet die Seite den Namen dieser Adresse an |
| Ihm den neuen Verbindungscode geben | Der Verbindungscode ändert sich nach einem [neuen Token](#new-token) und bei jedem Start auf Weg ③ mit einem dynamischen Port.<br>Drücken Sie am Computer auf **📷 Aktualisieren** und lesen Sie den QR-Code erneut: Derselbe Name erhält den neuen Verbindungscode.<br>Oder scannen Sie mit **📷 Scannen** und drücken Sie auf den Namen des Computers |
| Seinen Verbindungscode sehen | **Code** zeigt den Verbindungscode unter dem Namen und blendet ihn wieder aus |
| Ihn auf Ihren Computer bringen | Drücken Sie auf **Kopieren** oder auf einem Smartphone auf **Senden** (an einen Messenger oder per E-Mail).<br>Fügen Sie den Verbindungscode auf Ihrem Computer in die dortige Seite ein |
| Ihn aufwecken | **⏰ Aufwecken**: Ein anderer Computer in seinem Netzwerk, der jetzt von dieser Seite aus verbunden ist und gesteuert wird, sendet ihm das Signal von Wake-on-LAN.<br>Die Schaltfläche erscheint für einen Computer, der beim Verbinden die Daten seiner Netzwerkkarte gemeldet hat |
| Ihm einen anderen Namen geben | ✎ |
| Ihn vergessen | ✕ |

✅ Um einen Computer aufzuwecken, schalten Sie Wake-on-LAN für seine Netzwerkkarte an zwei Stellen ein. Eine ist sein BIOS oder
UEFI. Die andere ist der Treiber der Karte in Windows: **Energieverwaltung**, **Das Gerät kann den Computer aus dem
Ruhezustand aktivieren**. Ein Computer am Kabel lässt sich zuverlässiger aufwecken als einer im Wi-Fi.

Die Seite speichert auch einen Verbindungscode, den Sie von Hand einfügen, nachdem der Remotecomputer Sie hereingelassen hat. Die
Seite speichert ihn unter dem Namen, den der Remotecomputer nennt, und ✎ gibt ihm Ihren Namen. Die Antwort `rd1a.…` von Weg ④
gilt nur für ein Treffen. Scannen Sie die Antwort, kommt sie in ihr Feld und verbindet, aber die Seite speichert sie nicht.

Die Seite speichert 20 Computer, den zuletzt verwendeten zuerst, in dem Browser, in dem Sie die Seite öffnen. Ein anderer Browser
oder ein anderes Gerät hat seine eigene Liste.

**📷 Scannen** zeigt die Kamera auf der Seite, wenn der Browser es erlaubt:

- Eine Seite, die aus dem Ordner „Downloads“ eines Smartphones geöffnet wurde, erhält keine Kamera. Dann öffnet **📷 Scannen** die
  Kamera-App des Smartphones. Sie fotografieren den Code, und die Seite liest den Code auf dem Foto.
- Auf einem Computer ohne Kamera fragt **📷 Scannen** nach einem Bild, etwa einem Screenshot des Fensters des Programms.

Den Code liest der eigene Codeleser des Browsers, wenn der Browser einen hat (Chrome auf Android). Sonst liest die Seite den Code
selbst.

### Die Sprache der Seite

Die Seite spricht zehn Sprachen: Englisch, Vereinfachtes Chinesisch (简体中文), Traditionelles Chinesisch (繁體中文), Japanisch (日本語),
Koreanisch (한국어), Deutsch, Französisch (Français), Spanisch (Español), Portugiesisch (Português) und Italienisch (Italiano). Sie
übernimmt die Sprache Ihres Browsers. Ist die Browsersprache keine dieser Sprachen, spricht die Seite Englisch. Dieselben zehn
Sprachen gelten für diese Anleitung: siehe die Liste der Sprachen oben.

Um die Sprache zu ändern, nutzen Sie die Liste oben rechts auf der Seite. Drücken Sie in einer Sitzung in der Leiste auf ⋯: Die Liste
steht unten im Menü ⋯. Die Seite speichert Ihre Wahl im Browser. Die Startseite ändert sich sofort.
Ein Computer, der schon geöffnet ist, ändert die Sprache, wenn Sie sich erneut mit ihm verbinden.

Die Seite übersetzt nicht, was vom Remotecomputer kommt: die Namen von Dateien und Ordnern, den Namen des Computers und die
Meldungen des Browsers. Das Bild der Konsole des Programms im Diagramm bleibt Englisch.

### Die Sprache des Programms

Das Programm und die Android-App sprechen dieselben zehn Sprachen wie die Seite. Das Programm übernimmt die Sprache des Systems.
Die App übernimmt die Sprache des Telefons oder die Sprache, die Sie für die App in den Einstellungen von Android wählen. Ist die
Sprache des Systems keine der zehn, spricht das Programm Englisch.

Um die Sprache des Programms zu ändern, drücken Sie bei der ersten Frage **6** und wählen Sie eine Sprache aus der Liste. Das
Programm speichert Ihre Wahl in `adhoc-remotedesk.settings`. Von einer Konsole oder einem Skript aus nutzen Sie `--lang <code>`
(siehe [Programmoptionen](#program-options)). Die Zeilen der [file activity](#file-activity) bleiben in jeder Sprache Englisch,
weil andere Programme sie lesen können.

<a id="in-a-session"></a>

## In einer Sitzung

Während einer Sitzung liegt die Leiste der Seite über dem oberen Rand des Bildschirms des Remotecomputers. Um die Leiste
auszublenden und den ganzen Bildschirm zu erhalten, ziehen Sie die Leiste an ihrem Griff nach oben oder drücken Sie auf den Griff.
Der Griff ist die kurze Lasche mit drei Strichen unter der Leiste. Ziehen oder drücken Sie den Griff erneut, um die Leiste
zurückzuholen. Die Seite merkt sich, wo Sie die Leiste gelassen haben.

Links in der Leiste sehen Sie:

- einen Punkt: grün, wenn Sie steuern, blau, wenn Sie zusehen, gelb, wenn sich die Seite erneut verbindet
- einen kleinen Punkt für die Videoverbindung: grün (**Videoverbindung: gut**), bernsteinfarben (**Videoverbindung: langsam**) oder rot
  (**Videoverbindung: schwach**). Halten Sie die Maus darüber, um die Worte zu lesen
- den Namen des Computers
- den Weg der Sitzung: **Direkt**, oder **Über das Relay** auf Weg ③, bis sich die Seite und das Programm direkt getroffen haben
- wer zusieht und wer steuert
- **Steuerung übernehmen**, wenn Sie nur zusehen

Rechts stehen die Schaltflächen, jede mit einem Symbol. Zeigen Sie mit der Maus auf eine Schaltfläche, um einen Hinweis zu sehen,
was sie bewirkt:

| Schaltfläche | Was sie bewirkt |
|:--|:--|
| ◁ ○ □ | Nur bei einem Smartphone: die Tasten „Zurück“, „Start“ und „Zuletzt verwendete Apps“ des Smartphones |
| ⌨ | Nur bei einem Gerät mit Touchscreen: blendet die Bildschirmtastatur ein oder aus.<br>Ein Tippen auf den Bildschirm öffnet die Tastatur nicht |
| ✏️ | Ihre Maus oder Ihr Finger zeichnet über den Bildschirm des Remotecomputers und steuert ihn nicht (siehe [Über den Bildschirm zeichnen](#drawing-over-the-screen)).<br>Solange das Zeichnen aktiv ist, zeichnet ➚ Pfeile, und die runde Schaltfläche wechselt die Farbe |
| 🔊 | Schaltet den Ton des Remotecomputers auf Ihrem Gerät ein oder aus.<br>Beim Verbinden aus |
| 🎤 | Spielt Ihr Mikrofon über die Lautsprecher des Remotecomputers ab.<br>Beim Verbinden aus |
| ⬆ | Sendet Dateien von Ihrem Gerät in den Ordner „Downloads“ des Remotecomputers.<br>Sie können Dateien und Ordner auch auf den Bildschirm ziehen (siehe [Dateien per Ziehen und Ablegen](#files-by-drag-and-drop)) |
| ⬇ | Der Benutzer des Remotecomputers wählt eine Datei aus, und die Seite speichert sie auf Ihrem Gerät.<br>Mit einem Empfangsordner (siehe unten) schreibt die Seite sie dorthin |
| 📁 | Öffnet den Dateibereich: die Laufwerke und Ordner des Remotecomputers (siehe [Der Dateibereich](#the-file-panel)).<br>Nur der Betrachter, der steuert, sieht ihn, und nur wenn der Benutzer des Remotecomputers **Browse** einschaltet |
| **Ganz / 1:1 / %** | Wie der Remotebildschirm in Ihr Fenster passt: der ganze Bildschirm, 1:1 oder Ihr Zoom in Prozent.<br>Siehe die Liste unter dieser Tabelle |
| ⛶ | Vollbild.<br>**Alt+Tab**, die Windows-Taste und andere Systemtasten gehen ebenfalls an den Remotecomputer |
| ⋯ | Die Schaltfläche mit drei Punkten. Sie öffnet das Menü der Einstellungen, die Sie nur gelegentlich ändern (siehe unten) |
| Roter Stecker | Trennt die Verbindung |

Die Schaltfläche **Ganz / 1:1 / %** und die Ansicht:

- **Ganz**: Der Bildschirm des Remotecomputers passt in Ihr Fenster.
- **1:1**: Ein Pixel des Remotebildschirms ist ein Pixel Ihres Bildschirms, und Text ist so groß wie auf dem Remotecomputer.
  Nutzen Sie diese Ansicht, um einen großen Bildschirm von einem kleinen aus zu sehen. Bewegen Sie den Zeiger oder einen Finger an
  einen Rand des Fensters, und die Ansicht bewegt sich in diese Richtung.
- **%**: Ihr Zoom. Bewegen Sie zwei Finger auseinander oder zusammen, um die Ansicht um den Punkt zwischen ihnen zu zoomen, wie in
  AnyDesk. Die Schaltfläche zeigt dann den Zoom in Prozent.
- Zwei Finger, die sich gemeinsam bewegen, verschieben eine gezoomte Ansicht oder eine 1:1-Ansicht. Ist der ganze Bildschirm im
  Blick, scrollen sie auf dem Remotecomputer.
- Auf einem Trackpad zoomt das Zusammenziehen oder Spreizen die Ansicht wie zwei Finger.
- Drücken Sie die Schaltfläche, um zwischen **Ganz** und **1:1** zu wechseln. Drücken Sie sie nach einem Zoom, sehen Sie wieder den
  ganzen Bildschirm.
- Ändert sich die Pixeldichte Ihres Fensters (der Zoom des Browsers, oder das Fenster geht auf einen anderen Bildschirm), folgen
  die Ansicht 1:1 und **Anpassen** ihr.
- Die Seite merkt sich Ganz und 1:1 für das nächste Mal.

Das Menü ⋯:

| Eintrag | Was er bewirkt |
|:--|:--|
| Die Zahlen oben | Die Bildgröße, die Bilder pro Sekunde, die Netzwerkgeschwindigkeit und wie lange die Erfassung, die Kodierung und die Dekodierung dauern |
| Die Liste der Bildschirme | Zeigt einen anderen Bildschirm des Remotecomputers.<br>Der Bildschirm, an dem der Benutzer des Remotecomputers arbeitet, ist markiert |
| **Anpassen** | Die Auflösung des Remotecomputers folgt der Größe Ihres Fensters.<br>Schalten Sie es aus oder gehen Sie, kehrt die Auflösung zu dem zurück, was sie war |
| **Auto · 60 fps** | Legt die höchste Zahl an Bildern pro Sekunde fest, die der Remotecomputer sendet.<br>Jedes Drücken ändert sie: **30 fps**, dann **60 fps**, dann wieder **Auto**.<br>**Auto** folgt der Bildwiederholrate Ihres Bildschirms, bis 120.<br>Mehr Bilder sind flüssiger, belasten aber das Netzwerk und den Remotecomputer stärker.<br>Die Seite merkt sich die Wahl |
| **Daten: auto** | Legt fest, wie viel Ihres Netzwerks das Video höchstens belegen darf.<br>Jedes Drücken ändert es: **Daten: bis 8 Mbit/s**, dann 4, 2 und 1 Mbit/s, dann wieder **Daten: auto**.<br>Bei **auto** folgt das Programm der Geschwindigkeit Ihres Netzwerks von selbst.<br>Die Seite merkt sich die Wahl |
| **Auswahl holen** | Holt die Dateien, die in einem Dateimanager auf dem Remotecomputer ausgewählt sind, etwa im Explorer. Wählen Sie sie dort zuerst aus.<br>Die Stelle ist der Punkt, an dem Ihr Zeiger zuletzt über dem Bildschirm war. Die Dateien kommen als die Dateien, die der Benutzer des Remotecomputers kopiert hat: siehe unten **Hier speichern**.<br>Ist dort nichts ausgewählt, sagt die Leiste **Auf dem Remotecomputer ist nichts ausgewählt**.<br>Nur der Betrachter, der steuert, sieht diesen Eintrag |
| **Dateien auffangen** | Lässt den Benutzer des Remotecomputers Dateien per Ziehen und Ablegen an Sie senden. Ein kleines Feld erscheint unten rechts auf dem Bildschirm des Remotecomputers. Der Benutzer des Remotecomputers zieht Dateien aus einem Fenster dort auf das Feld, und sie kommen auf Ihr Gerät. Das Feld bleibt für weitere Ablagen, bis Sie den Eintrag erneut drücken: Er sagt dann **Auffangen beenden**.<br>Das Feld funktioniert, wenn das Programm in der Sitzung des Benutzers läuft, der dort sitzt. Nur der Betrachter, der steuert, sieht diesen Eintrag, und nur wenn der Benutzer des Remotecomputers Dateien und die Zwischenablage zulässt |
| **Empfangsordner: keiner** | Wählt einen Ordner Ihres Geräts für die Dateien, die der Remotecomputer sendet. Der Eintrag zeigt dann den Namen des Ordners nach **Empfangsordner:** (siehe [Dateien per Ziehen und Ablegen](#files-by-drag-and-drop)).<br>**Empfangsordner nicht verwenden** vergisst den Ordner. Nur Chrome und Edge auf einem Computer |
| **Ctrl und Cmd tauschen** | Nur auf einem Mac. Cmd sendet Ctrl an den Remotecomputer, und Ctrl sendet die Windows-Taste. Nutzen Sie es mit einem Windows- oder Linux-Remotecomputer, damit Cmd+C dort kopiert.<br>Die Seite merkt sich die Wahl |
| **Zeiger sperren** | Ihre Maus bewegt den Zeiger des Remotecomputers ohne Grenzen, für Spiele und 3D.<br>**Esc** gibt den Zeiger frei |
| **Admin-Rechte anfordern** | Unter Windows wird der Benutzer des Remotecomputers um Bestätigung gebeten.<br>Dann können Sie auch in Programmen arbeiten, die als Administrator laufen |
| **Ctrl+Alt+Del** | Sendet Ctrl+Alt+Del: Die Tastatur Ihres Geräts kann das nicht, weil sein eigenes System es abfängt.<br>Unter Windows funktioniert es, wenn das Programm als Dienst läuft ([Start with Windows](#start-with-windows)) |
| **Sichtschutz: aus / ein** | Windows: Der Bildschirm des Remotecomputers wird für alle vor Ort schwarz, und seine eigene Maus und Tastatur reagieren nicht. Sie sehen und steuern ihn weiterhin.<br>Er endet, wenn Sie gehen oder ein anderer Betrachter die Steuerung übernimmt |
| **Remotecomputer neu starten** | Der Remotecomputer startet nach Ihrer Bestätigung neu. Nicht gespeicherte Arbeit in seinen Programmen geht verloren.<br>Läuft das Programm als Dienst, wartet die Seite bis zu 10 Minuten und verbindet sich erneut |

Das Menü bietet nur an, was der Benutzer des Remotecomputers den Betrachtern erlaubt ([Einstellungen des Programms](#settings-of-the-program)).

**Der Codec.** Der Remotecomputer sendet H.265-Video, wenn seine Grafikhardware H.265 kodiert und Ihr Browser es dekodiert. Sonst
sendet er H.264. Sie wählen nicht: Das Programm und die Seite einigen sich von selbst. Sehen mehrere Betrachter denselben
Bildschirm, erhalten alle den Codec, den jeder von ihnen dekodiert.

Auf einem schmalen Bildschirm, etwa dem eines Smartphones, hat die Leiste keinen Platz für die Dateischaltflächen und die
Vollbildschaltfläche. Diese Schaltflächen sind auch im Menü ⋯, und der Name des Computers steht im Hinweis des Punktes.

Außerdem:

- **Tastatur.** Es gilt das Tastaturlayout des Remotecomputers, als wäre Ihre Tastatur an den Remotecomputer angeschlossen.
- **Zwischenablage.** Kopierter Text und kopierte Bilder gehen in beide Richtungen. Ein Bild geht als PNG, bis 16 MB. Kopieren Sie
  ein Bild auf Ihrem Gerät und drücken Sie **Strg+V** auf der Seite. Das Bild geht in die Zwischenablage des Remotecomputers und
  wird dort eingefügt, wo der Fokus ist. Der Browser fragt einmal nach der Erlaubnis, die Zwischenablage zu lesen.
- **Dateien über die Zwischenablage, zum Remotecomputer.** Kopieren Sie Dateien oder Ordner im Dateimanager Ihres Geräts und
  drücken Sie **Strg+V** auf der Seite. Sie gehen in die Zwischenablage des Remotecomputers. Dann legt das Einfügen sie dort ab,
  wo der Fokus ist, etwa in einem Ordner im Explorer oder in einer Nachricht in einem Messenger.
- **Dateien über die Zwischenablage, vom Remotecomputer.** Kopiert der Benutzer des Remotecomputers dort Dateien, sagt die Leiste,
  wie viele, und zeigt **Hier speichern**. Mit einem Empfangsordner gehen die Dateien sofort dorthin. Ohne einen drücken Sie
  **Hier speichern** und wählen einen Ordner: Die Dateien gehen dorthin, mit ihren Ordnern. Ein Browser, der nicht in einen Ordner
  schreiben kann, lädt sie stattdessen einzeln herunter. Ein Name, der schon vergeben ist, erhält eine Nummer, wie im Empfangsordner: Eine gespeicherte Datei ersetzt nie eine andere.
- **Berührung.** Bis zu zehn Finger unter Windows und unter Linux mit Wayland.
- **Wiederverbinden.** Bricht die Verbindung ab, versucht es die Seite 10-mal erneut. Der erste Versuch kommt nach 0,4 Sekunden,
  die nächsten kommen im Abstand von 2, 4, 8, 16 und dann 30 Sekunden. Kommt das Netzwerk zurück, versucht es die Seite sofort.
  Solange die Registerkarte verborgen ist, versucht es die Seite nicht: Sie versucht es, wenn Sie die Registerkarte zeigen. Nach
  einem Neustart, den Sie angefordert haben, versucht sie es 10 Minuten lang alle 10 Sekunden.
- **Verborgene Registerkarte.** Solange die Seite in einer Registerkarte im Hintergrund oder in einem minimierten Fenster ist,
  sendet der Remotecomputer kein Video und verbraucht dafür nichts. Das Bild kommt zurück, wenn Sie zurückkehren.
- **Langsames Netzwerk.** Das Bild wird gröber, statt zu ruckeln. Der Remotecomputer senkt die Qualität, wenn das Netzwerk
  zurückfällt, und erhöht sie wieder, wenn das Netzwerk mithält. Hört ein Betrachter, der allein ist, eine Weile auf, die Bilder zu
  bestätigen, verwirft das Programm die wartenden Bilder und sendet ein neues ganzes Bild.
- **Schwaches Netzwerk.** Bleibt die Videoverbindung einige Sekunden schwach, sagt die Leiste einmal in einer Sitzung `Das Netzwerk
  wirkt schwach: Das Bild kann ruckeln.` Eine Schaltfläche daneben, etwa **Daten auf 4 Mbit/s begrenzen**, setzt die Datengrenze
  eine Stufe tiefer (siehe **Daten** im Menü ⋯).
- **Ein eingefrorenes Bild.** Die Seite überwacht den Videodekoder Ihres Browsers. Friert der Dekoder ein oder schlägt er fehl,
  erstellt die Seite einen neuen. Schlägt er immer wieder fehl, verbindet sich die Seite erneut und sagt es Ihnen in der Leiste.
  Schlägt H.265 fehl, verbindet sich die Seite erneut, fragt nur nach H.264 und sagt es Ihnen in der Leiste. Diese Wahl gilt für
  diesen Computer, bis Sie die Registerkarte schließen.
- **Bildschirm bleibt an.** Solange eine Sitzung läuft und Sie die Seite sehen, bleibt der Bildschirm Ihres Geräts an. Die Seite
  bittet den Browser darum, was auch immer die Akkueinstellung des Smartphones ist.
- **Mac-Tastatur.** Eine Taste, die Sie mit **Cmd** drücken, wird mit **Cmd** losgelassen, sodass keine Taste auf dem Remotecomputer
  gedrückt bleibt.

<a id="files-by-drag-and-drop"></a>

### Dateien per Ziehen und Ablegen

**Zum Remotecomputer.** Ziehen Sie Dateien und Ordner aus Ihrem Dateimanager und legen Sie sie auf dem Bildschirm ab. Ein Ordner
geht mit allen seinen Dateien und Ordnern, bis zu 100 000 Dateien in einer Ablage. Die erste Datei einer Ablage hat jede Größe. Eine
weitere Datei geht nur, solange die Dateien der Ablage zusammen 1 TiB oder weniger haben. Hat ein Ordner keine Dateien, geht nichts
von ihm. Nur der Betrachter, der steuert, kann Dateien ablegen, und nur wenn der Benutzer des Remotecomputers Dateien zulässt.

- **Der Zeiger folgt Ihrer Hand.** Während Sie ziehen, bewegt sich der Zeiger des Remotecomputers mit Ihrem. Neben Ihrem Zeiger
  sagt ein Hinweis, wohin die Dateien gehen:
  - **Nach {Name} kopieren**: der Ordner des Explorer-Fensters oder der Desktop unter dem Zeiger.
  - **Nach Downloads kopieren**: der Ordner „Downloads“ des Remotecomputers.
  - **Nach Downloads kopieren** und ein Programmname in Klammern, dann **nimmt kein Ablegen an**: Unter dem Zeiger ist ein
    Programm, und die Dateien gehen nach Downloads.
  - Kein Hinweis: Dort kann nichts abgelegt werden.
- **Wo die Dateien landen.** Unter Windows gehen die Dateien in den Ordner unter dem Zeiger, wenn Sie sie ablegen. In allen
  anderen Fällen gehen sie in den Ordner „Downloads“. Eine Datei ersetzt nie eine andere Datei: Die neue erhält einen Namen wie
  `report (2).txt`.

**Vom Remotecomputer.** Die Seite speichert, was der Remotecomputer sendet, auf eine von zwei Arten:

- **Mit einem Empfangsordner.** Drücken Sie im Menü ⋯ auf **Empfangsordner: keiner** und wählen Sie einmalig einen Ordner Ihres
  Geräts. Die Seite merkt sich den Ordner, und der Menüeintrag zeigt seinen Namen. Die Seite schreibt dann jede Datei Stück für
  Stück in den Ordner und behält keine Kopie im Speicher, sodass eine große Datei kein Problem ist. Ein Ordner des Remotecomputers
  behält seine Ordner. Ein Name, der schon vergeben ist, erhält eine Nummer: `report (2).txt`. Eine Übertragung, die fehlschlägt
  oder die Sie abbrechen, hinterlässt keinen Teil der Datei.
  Wenn Sie sich erneut verbinden, kann der Browser Sie bitten, das Schreiben in den Ordner zu erlauben. Der Eintrag sagt dann
  **(zum Erlauben drücken)**. Die Seite fragt bei Ihrem ersten Drücken oder Tastendruck in der Seite, oder Sie drücken den Eintrag.
- **Ohne einen Empfangsordner.** Die Seite sammelt die Datei im Speicher, und der Browser lädt sie herunter. **Hier speichern**
  fragt jedes Mal nach einem Ordner.

Die Seite speichert eine Datei des Remotecomputers nur, wenn Sie Dateien angefordert haben: mit einer Schaltfläche, im Dateibereich,
mit einem Einfügen oder bei eingeschaltetem **Dateien auffangen**. Eine Datei, die ohne Anforderung kommt, wird verworfen. Eine Datei,
die mehr Bytes hat, als der Remotecomputer sagte, schlägt fehl, und die anderen Dateien gehen weiter.

Die Seite bereinigt jeden Namen, den der Remotecomputer sendet, bevor sie die Datei speichert, mit einem Empfangsordner oder ohne: Sie
entfernt `\`, `:`, Steuerzeichen, die Zeichen, die den Text umdrehen, und die Zeichen ohne Breite, kürzt einen Namen auf 240 Zeichen
und lehnt `.` und `..` in einem Pfad sowie einen Pfad ab, der tiefer als 32 Ordner ist.

**Gruppen von Dateien.** Die Dateien einer Ablage, eines Einfügens oder eines Ordners gehen als Gruppe. Sie gehen nacheinander,
und die Seite wartet nicht auf die Antwort zu jeder Datei. Bis zu 64 Dateien und 64 MiB warten gleichzeitig auf eine Antwort. Der
Remotecomputer antwortet in der Reihenfolge der Dateien. Schlägt eine Datei fehl, betrifft das nur diese Datei, und die
anderen Dateien gehen weiter.

Solange eine Gruppe geht, sagt die Zeile in der Leiste **Datei 3 von 12** mit dem Namen und dem Prozentwert. Sie zeigt auch die
Größe der Gruppe und die Zahl der fehlgeschlagenen Dateien. Nach 2 Sekunden zeigt sie auch die Geschwindigkeit und die
verbleibende Zeit. Bewegt sich 10 Sekunden lang nichts, sagt die Zeile es. Am Ende sagt die Zeile zum Beispiel **11 Dateien
gespeichert, 1 fehlgeschlagen:** und nennt den Namen und den Grund der ersten fehlgeschlagenen Dateien (höchstens drei).
**Abbrechen** in der Leiste stoppt die Gruppe und entfernt die halbe Datei.

Eine Übertragung kann nicht starten, solange eine andere läuft. Die Seite lehnt dann eine Ablage ab, und die Leiste sagt **Bitte
warten: Eine Datei ist unterwegs.** Ein Ordner, den der Remotecomputer sendet, kommt auch als Gruppe. Die Gruppe endet, wenn das
Programm sagt, dass es die letzte Datei gesendet hat.

<a id="the-file-panel"></a>

### Der Dateibereich

Der Dateibereich ist eine Schublade links auf der Seite. Er zeigt die Laufwerke und Ordner des Remotecomputers, wie es ein
Dateimanager tut. Sie öffnen dort einen Ordner, und die Dateien, die Sie ablegen, gehen genau in diesen Ordner. Nichts wird aus
dem erraten, was auf dem Bildschirm unter dem Zeiger liegt.

Die Schaltfläche 📁 oder **Dateien** im Menü ⋯ öffnet den Bereich. Die Schaltfläche erscheint nur, wenn der Benutzer des
Remotecomputers **Browse** eingeschaltet hat (siehe [Einstellungen des Programms](#settings-of-the-program)), wenn Dateien
erlaubt sind und wenn Sie den Computer steuern. Drücken Sie die Schaltfläche **×** oder **Esc**, um den Bereich zu schließen. Der
Bereich bleibt offen oder geschlossen, bis die Sitzung endet. Auf einer schmalen Seite nimmt der Bereich die ganze Breite ein.
Solange der Bereich den Fokus hat, gehen Ihre Tasten an den Bereich und nicht an den Remotecomputer. Drücken Sie auf den
Bildschirm, um Tasten wieder an den Computer zu senden.

- **Die erste Ebene.** Der Bereich zeigt die Verknüpfungen (Desktop, Downloads, Dokumente, Bilder) und die Laufwerke. Ein Laufwerk
  zeigt seine Bezeichnung und einen Balken mit seinem freien und seinem gesamten Speicherplatz.
- **Bewegen.** Drücken Sie einmal auf einen Namen, um ihn auszuwählen, und zweimal oder **Enter**, um einen Ordner zu öffnen.
  **Backspace** oder die Schaltfläche ↑ geht einen Ordner nach oben, und ← geht zurück. Der Pfad über der Liste ist eine Reihe von
  Namen: Drücken Sie auf einen, um dorthin zu springen. Drücken Sie auf den leeren Teil des Pfades oder **Strg+L**, um einen Pfad
  einzugeben. Die Pfeiltasten, **Pos1**, **Ende** sowie **Bild auf** und **Bild ab** bewegen die Auswahl. Ein Buchstabe springt zum
  nächsten Namen, der mit ihm beginnt. **Strg** und **Shift** wählen mehr als einen Namen aus; **Strg+A** wählt alle aus. ⟳ oder
  **F5** liest den Ordner erneut.
- **Lange Ordner.** Der Bereich fragt jeweils 500 Namen ab und fragt den nächsten Teil ab, wenn Sie ans Ende scrollen.
- **Zwei Ansichten.** Der Schalter oben rechts im Bereich wählt die Ansicht. **Kompakte Ansicht** zeigt ein Symbol und einen Namen,
  in Spalten, die von oben nach unten und dann nach rechts laufen, wie die Listenansicht des Datei-Explorers. **Tabellenansicht**
  zeigt den Namen, die Größe und das Datum. Die Seite merkt sich Ihre Wahl.
- **Ausgeblendete Dateien.** Ausgeblendete Dateien erscheinen nur, wenn **Ausgeblendete Dateien anzeigen** eingeschaltet ist. Es
  ist zuerst ausgeschaltet.
- **Verknüpfungen.** Eine Verknüpfung, eine Junction oder ein anderer Reparsepunkt erscheint mit einem eigenen Symbol. Der Bereich
  öffnet sie nie, und der Remotecomputer folgt ihr nie.
- **Neuer Ordner.** **Neuer Ordner** fragt nach einem Namen und erstellt den Ordner im geöffneten Ordner. Ein Name hat einen Teil:
  Er enthält weder `/` noch `\`.
- **Hochladen.** Legen Sie Dateien und Ordner auf einem Ordner in der Liste ab: Die Dateien gehen in diesen Ordner. Legen Sie sie
  auf dem leeren Teil der Liste ab: Sie gehen in den geöffneten Ordner. Der Ordner unter Ihrer Hand hat einen Rahmen, und ein
  Hinweis sagt **Nach {Name} kopieren**. **Dateien hochladen** und **Ordner hochladen** senden in den geöffneten Ordner. Ein Ordner
  geht mit allen seinen Dateien und Ordnern, wie auf dem Bildschirm. Die erste Ebene hat keinen geöffneten Ordner: Legen Sie dort
  auf einem Laufwerk oder einer Verknüpfung ab. Der Bereich zeigt jede Datei, während sie geht. Endet die Übertragung, wird die
  Liste erneut gelesen. Kann der Remotecomputer die Dateien nicht in den Ordner übernehmen, sagt der Bereich das, und keine Datei
  geht.
- **Herunterladen.** Wählen Sie Dateien und Ordner aus und drücken Sie **Herunterladen**, oder drücken Sie zweimal auf eine
  Datei. Der Remotecomputer sendet sie nacheinander, und die Seite speichert sie, wie sie die anderen Dateien des Computers
  speichert (siehe [Dateien per Ziehen und Ablegen](#files-by-drag-and-drop)). Beim ersten Mal bittet die Seite Sie, einen
  Empfangsordner zu wählen. Ein Ordner des Remotecomputers kommt mit seinen Ordnern. Sie können keine weitere Übertragung
  starten, solange Dateien kommen. Ein Laufwerk und eine Verknüpfung lassen sich nicht herunterladen.
  Sie können die ausgewählten Namen auch ziehen und außerhalb der Seite loslassen, auf Ihrem Desktop oder in einem Ordnerfenster.
  Das bewirkt dasselbe wie **Herunterladen**.
  Der Browser kann den Empfangsordner nur kurz nach einem Drücken abfragen. Tut er es nicht, sagt die Seite, dass Sie
  **Herunterladen** drücken sollen.
- **Änderungen auf dem Remotecomputer.** Dieser Teil funktioniert nur, wenn der Benutzer des Remotecomputers **Browse** und
  **Change** (`--allow modify`) eingeschaltet hat. Dann erscheint eine zweite Reihe von Schaltflächen: **Umbenennen**, **Löschen**,
  **Ausschneiden**, **Kopieren** und **Einfügen**. Sie wirken auf die ausgewählten Namen. Der Bereich führt jeweils eine Änderung
  aus und liest den Ordner nach jeder erneut. Die Leiste zeigt das Ergebnis, etwa **3 Elemente gelöscht** oder
  **2 erledigt, 1 fehlgeschlagen:** mit dem Namen des ersten Elements, das fehlgeschlagen ist, und dem Grund. Ein Laufwerk, eine
  Verknüpfung und ein Name mit einem Ersatzzeichen lassen sich nicht ändern.
  - **Umbenennen (F2).** Der Name wird zu einem Feld, wobei der Name ohne seine Erweiterung ausgewählt ist. **Enter** übernimmt
    und **Esc** bricht ab. Der Bereich prüft den neuen Namen sofort, mit den Regeln des Remotesystems: weder `/` noch `\`, kein
    Steuerzeichen, nicht `.` oder `..`, höchstens 255 Zeichen. Unter Windows gibt es weitere Regeln: keines der Zeichen `<>:"|?*`,
    kein Punkt oder Leerzeichen am Ende, kein Gerätename wie `CON`. Ein Name, der schon vorhanden ist, wird abgelehnt.
  - **Löschen (Entf).** Der Bereich fragt zuerst, mit der Anzahl und den ersten Namen. **Abbrechen** hat den Fokus.
    **In Papierkorb verschieben** sendet die Elemente in den Papierkorb des Benutzers des Remotecomputers, der sie dort
    wiederherstellen kann. Nichts wird endgültig gelöscht. Kann der Papierkorb ein Element nicht aufnehmen, bleibt es, und der
    Bereich sagt das. Ein Smartphone hat keinen Papierkorb, daher sagt der Bereich, dass die Dateien nicht von der Seite aus
    gelöscht werden können.
  - **Ausschneiden, Kopieren und Einfügen (Strg+X, Strg+C, Strg+V).** Die Namen werden in der Seite gehalten, nicht in der
    Zwischenablage Ihres Geräts oder des Remotecomputers, und sie werden vergessen, wenn die Sitzung endet. Ein ausgeschnittener
    Name erscheint abgeblendet. **Einfügen** legt die Elemente in den geöffneten Ordner oder in den Ordner, den Sie ausgewählt
    haben, wenn Sie nur einen Ordner ausgewählt haben. Ein Ordner kann nicht in sich selbst gehen.
  - **Ziehen.** Ziehen Sie einen Namen oder die ausgewählten Namen auf einen Ordner in der Liste oder auf einen Namen des Pfades,
    um sie dorthin zu verschieben. Halten Sie **Strg**, um zu kopieren. Das Ziel hat einen Rahmen, und ein Hinweis sagt etwa
    **2 Elemente nach {Name} verschieben** oder **2 Elemente nach {Name} kopieren**. Das ist keine Ablage von Dateien von Ihrem
    Gerät: Diese lädt hoch.
  - **Grenzen.** Der Bereich sendet bis zu 256 Namen auf einmal. Ein Name, der im Zielordner ist, wird nie überschrieben: Dieses
    Element schlägt mit **ist bereits vorhanden** fehl. Der Remotecomputer ändert manche Orte nie, etwa die Wurzel eines
    Laufwerks, die Systemordner und den Ordner des Programms selbst. Der Bereich sagt, dass ein solches Element geschützt ist.
- **Wenn es fehlschlägt.** Der Bereich sagt es in Worten: kein solcher Ordner, vom System des Remotecomputers nicht erlaubt, kein
  Ordner, der Pfad wird abgelehnt, der Benutzer des Remotecomputers hat es nicht erlaubt, der Remotecomputer ist beschäftigt oder
  hat nicht innerhalb von 10 Sekunden geantwortet. **Erneut versuchen** fragt erneut.

Ein Name, den der Remotecomputer nicht so übernehmen konnte, wie er ist - Steuerzeichen oder mehr als 255 Zeichen -, erscheint mit
einem Ersatzzeichen und einer durchgestrichenen Linie. Der Bereich tut nichts damit.

<a id="drawing-over-the-screen"></a>

### Über den Bildschirm zeichnen

Um dem Benutzer des Remotecomputers zu zeigen, wo er tippen oder welches Feld er ausfüllen soll, zeichnen Sie auf den
Remotebildschirm, statt es zu erklären. Drücken Sie in der Leiste auf **✏️**. Solange das Zeichnen aktiv ist, zeichnet Ihre Maus
oder Ihr Finger, und der Remotecomputer erhält keine Eingabe.

| Sie | Der Benutzer des Remotecomputers sieht |
| --- | --- |
| Zeichnen eine Linie | Die Linie, über jedem Fenster, während Sie sie zeichnen |
| Tippen oder klicken | Einen Wellenring an dieser Stelle, der „hier“ sagt |
| **➚ Pfeil** ein, dann zeichnen | Einen Pfeil von dort, wo Sie begonnen haben, bis dorthin, wo Sie loslassen |
| **●** | Wechselt die Farbe: Rot, Gelb, Grün, Blau |

Jede Markierung bleibt einen Moment und verblasst von selbst in etwa 2,5 Sekunden. Die Markierungen lassen die Maus und die
Berührungen durch, sodass der Benutzer des Remotecomputers darunter weiterarbeitet. Sie sehen die Markierungen im Bild so, wie
der Benutzer des Remotecomputers sie sieht. Jeder Betrachter kann zeichnen, nicht nur der Betrachter, der steuert.

Um dem Benutzer des Remotecomputers einen Wert zum Eintippen zu geben, nutzen Sie die Zwischenablage. Kopieren Sie den Wert auf
Ihrem Gerät und drücken Sie **Strg+V** auf der Seite. Dann fügt der Benutzer des Remotecomputers den Wert in das Feld ein, das die
Markierung zeigt.

| Remotecomputer | Die Markierungen |
| --- | --- |
| Windows, macOS | Über allem angezeigt |
| Linux mit X11 | Angezeigt, wenn ein Compositor läuft (GNOME, KDE und die meisten Arbeitsumgebungen haben einen) |
| Linux mit Wayland | Nicht angezeigt: Wayland lässt kein Programm ein Fenster über die anderen legen |
| Android | Über den anderen Apps angezeigt, nachdem der Benutzer des Remotecomputers **Über anderen Apps einblenden** erlaubt hat.<br>Die App hat dafür eine Schaltfläche |

### Mehrere Betrachter

Bis zu 8 Geräte, die das Token haben, können gleichzeitig verbunden sein, und jedes Gerät zeigt den Bildschirm, den es gewählt hat.
Alle Betrachter sehen den Bildschirm, und ein Betrachter steuert:

![Mehrere Betrachter: Alle sehen den Remotebildschirm, und einer von ihnen steuert](../viewers.svg)

Die Leiste zeigt, wie viele Betrachter zusehen und wer steuert. Ein Betrachter, der hinzukommt, steuert sofort, und die anderen
sehen zu. Ein Betrachter, der zusieht, holt sich die Steuerung mit **Steuerung übernehmen** zurück. Die Tastatur, die Maus,
**Anpassen**, das Mikrofon, die Zwischenablage und die Dateien erreichen den Remotecomputer nur vom Betrachter, der steuert. Der
Remotecomputer gibt aus, wer hinzukommt und wer geht.

### Mehrere Computer gleichzeitig

Eine Seite kann sich gleichzeitig mit mehreren Remotecomputern verbinden, jeden in einer eigenen Registerkarte, und Sie ordnen sie
an, wie Sie möchten:

| Was Sie tun | Was geschieht |
| --- | --- |
| **+** rechts neben den Registerkarten | Das Formular erscheint wieder. Fügen Sie den Verbindungscode eines anderen Computers ein, und der Computer öffnet sich in einer eigenen Registerkarte neben den anderen.<br>**← Zurück zu den verbundenen Computern** kehrt zurück, ohne sich zu verbinden |
| Eine Registerkarte an den Rand eines anderen Computers ziehen | Der Bildschirm teilt sich: die beiden Computer nebeneinander oder übereinander.<br>Ziehen Sie weitere Registerkarten, und sie kacheln die Seite als Mosaik. Sie können die Ränder zwischen ihnen verschieben |
| Eine Registerkarte auf die Registerkarten einer anderen Gruppe ziehen | Die Registerkarte tritt dieser Gruppe bei |
| **▣** | Die Gruppe schwebt über den anderen, an beliebiger Stelle der Seite, in beliebiger Größe.<br>Drücken Sie erneut **▣**, um die Gruppe zurück zu den anderen zu legen |
| **⧉** | Der Computer öffnet sich in einem eigenen Browserfenster. Legen Sie das Fenster auf einen anderen Monitor oder neben andere Programme.<br>Schließen Sie das Fenster, kommt der Computer als Registerkarte zurück.<br>Blockiert der Browser das Fenster, sagt er es: Erlauben Sie Pop-ups für die Seite |
| ✕ auf einer Registerkarte | Trennt diesen Computer |

Eine Registerkarte zeigt den Namen ihres Computers, mit ⟳, solange die Verbindung verloren ist und sich die Seite erneut
verbindet.

Nur die Computer, die Sie sehen, senden ihre Bildschirme. Ein Computer hinter der Registerkarte eines anderen Computers oder unter
dem Formular erfasst und kodiert seinen Bildschirm nicht, und seine Verbindung trägt kein Video. Der Computer bleibt verbunden und
zeigt seinen Bildschirm sofort, wenn Sie auf seine Registerkarte drücken.

<a id="android"></a>

## Android

### Ein Smartphone als Remotecomputer

Die App `AdHocRemoteDesk.apk` aus dem Release ist für ein Smartphone oder ein Tablet mit Android 10 oder neuer. Sie zeigt den
Bildschirm des Smartphones auf derselben Seite, die Sie für einen Computer nutzen.

1. **Auf dem Smartphone** installieren Sie `AdHocRemoteDesk.apk`. Android fragt einmalig, ob Apps aus dieser Quelle erlaubt sind.
2. **Auf dem Smartphone** öffnen Sie AdHoc RemoteDesk und wählen einen der vier Wege, wie auf einem Computer.
3. **Auf dem Smartphone** drücken Sie **Show this screen**.
4. **Auf dem Smartphone** fragt Android, ob der Bildschirm angezeigt werden soll. Wählen Sie **den gesamten Bildschirm** (nicht eine
   einzelne App) und drücken Sie dann **Jetzt starten**. AdHoc RemoteDesk fragt Android nach dem ganzen Bildschirm.
5. **Auf dem Smartphone** senden Sie den Verbindungscode an die Person, die sich verbindet. Die App legt den Verbindungscode sofort
   in die Zwischenablage des Smartphones, als vertraulich markiert: Android 13 und neuer zeigen ihn nicht in der Vorschau der
   Zwischenablage. Wird nichts anderes kopiert, entfernt die App den Verbindungscode nach 60 Sekunden aus der Zwischenablage.
   **Share** unter dem Verbindungscode sendet ihn an einen Messenger.

Auf Weg ③ ist das Smartphone sofort für Sie bereit. Auf Weg ④ wartet es auf die Antwort der Seite: Fügen Sie die Antwort in die App
ein. **Details** öffnet, was die App zu jedem Schritt sagt.

Solange das Smartphone seinen Bildschirm zeigt, sagt eine Benachrichtigung es. **Stop** in der Benachrichtigung oder in der App
beendet die Anzeige.

Die App speichert ihr Token, wie das Programm, sodass sich das Token im Verbindungscode von einem Start zum nächsten nicht ändert.
Um die Verbindungscodes zu sperren, die Sie weitergegeben haben, drücken Sie unter **Show this screen** auf
**🔑 New token: the lines given before let nobody in**. Die App zeigt den neuen Verbindungscode beim nächsten Start.

Was das Smartphone in dieser Version tut:

| Was | Wie |
| --- | --- |
| Der Bildschirm | Die Hardware des Smartphones kodiert ihn, in der Größe, die der Encoder akzeptiert.<br>Dreht sich das Smartphone, dreht sich auch das Bild auf der Seite |
| Der Ton | Der Ton, den Apps abspielen, wenn sie Android erlauben, ihn aufzunehmen: Musik, Video, Spiele.<br>Anrufe nie.<br>Für den Ton fragt Android nach der Berechtigung für das Mikrofon |
| Ihre Finger und Ihre Maus | Tippen, Wischen, Ziehen, langes Drücken, zwei Finger. Das Smartphone erhält sie so, wie Sie sie ausführen, nicht danach.<br>Die linke Maustaste ist ein Finger, die rechte Taste ist **Zurück**, die mittlere Taste ist **Start**.<br>Das Rad scrollt |
| Die Tasten des Smartphones | **◁ ○ □** in der Leiste der Seite: Zurück, Start, Zuletzt verwendete Apps.<br>**Esc** ist ebenfalls Zurück |
| Ihre Tastatur | Was Sie eingeben, geht in das Feld mit dem Fokus auf dem Smartphone, in jeder Sprache, weil die Seite Zeichen sendet, nicht Tasten.<br>Ab Android 13 funktionieren Enter, Backspace, Entf, die Pfeile, Pos1 und Ende im Feld.<br>Vor Android 13 funktionieren nur Enter, Backspace und Entf (Enter ab Android 11) |
| Ihr Mikrofon | Drücken Sie auf der Seite **Mikrofon**, und das Smartphone spielt Ihre Stimme über seinen Lautsprecher ab.<br>Die App hält ihren eigenen Ton aus dem Ton heraus, den sie sendet, sodass Ihre Stimme nicht zu Ihnen zurückkommt |
| Text und Bilder vom Computer | **Strg+V** auf der Seite fügt sie in das Feld mit dem Fokus auf dem Smartphone ein. Ein Bild geht hinein, wenn die App auf dem Smartphone Bilder akzeptiert (ein Messenger tut das).<br>Lässt das Smartphone keine Steuerung zu, liegen sie in der Zwischenablage des Smartphones. Tippen Sie auf ein Feld, halten Sie und tippen Sie auf **Einfügen** |
| Text und Bilder zum Computer | **Strg+C** oder **Strg+X** auf der Seite kopiert auf dem Smartphone, und die Kopie geht sofort in die Zwischenablage des Computers.<br>Der Benutzer des Remotecomputers kann sie auch senden:<br>• in einer beliebigen App ausgewählter Text: **To the computer** im Auswahlmenü<br>• Text oder ein Bild, an AdHoc RemoteDesk geteilt, auch aus der Galerie<br>• alles Kopierte: **Send the clipboard** in der Benachrichtigung<br>Fügen Sie sie dann auf dem Computer ein |
| Dateien vom Computer | Sie gehen in den Ordner der App: `Android/data/org.unirail.adhoc.remotedesk/files/Download` |
| Dateien vom Smartphone | Drücken Sie auf der Seite **Datei holen**. Das Smartphone zeigt seine Dateiauswahl, der Benutzer des Remotecomputers wählt die Datei, und die Seite speichert sie.<br>Nur der Betrachter, der steuert, kann fragen. Das Smartphone zeigt höchstens 2 Dateiauswahlen gleichzeitig, für alle Betrachter zusammen |

Android lässt eine App die Zwischenablage nur lesen, solange die App im Vordergrund ist. Aus diesem Grund sendet das Smartphone
seine Zwischenablage nicht von selbst: Der Text geht nur, wenn ihn jemand sendet.

Für die Steuerung von der Seite aus und für die Markierungen muss der Benutzer des Remotecomputers einmalig zwei Berechtigungen
erteilen (siehe [Was auf dem Smartphone zu erlauben ist](#what-to-allow-on-the-phone)). Bis dahin zeigt das Smartphone nur seinen
Bildschirm, und die Leiste der Seite sagt **✋ Das Smartphone lässt noch keine Steuerung zu**. Die Meldung verschwindet, sobald der
Benutzer des Remotecomputers die Steuerung einschaltet.

Solange AdHoc RemoteDesk den Bildschirm zeigt, bleibt der Bildschirm des Smartphones an, weil Android die Anzeige beendet, wenn
sich das Smartphone sperrt. Sperrt sich das Smartphone trotzdem oder beendet jemand die Anzeige über die Systemleiste, sagt das
Smartphone es in einer Benachrichtigung. Öffnen Sie dann AdHoc RemoteDesk und zeigen Sie den Bildschirm erneut.

**Battery saving** ist eine Einstellung der App: **Off**, **Auto** oder **On**. Standard ist **Auto**. Ist das Sparen eingeschaltet,
sendet das Smartphone ein kleineres Bild mit höchstens 30 Bildern pro Sekunde, und ein Bildschirm, der sich nicht ändert, wird
nach 1,5 Sekunden erneut gesendet, nicht nach 0,25 Sekunden. Der Preis ist eine etwas größere Verzögerung, wenn sich der Bildschirm
zu ändern beginnt. **Auto** schaltet das Sparen ein, wenn der Akku bei 20 % oder darunter ist oder der Energiesparmodus an ist,
und schaltet es aus, solange das Smartphone lädt. **On** lässt das Sparen auch an, während das Smartphone lädt. Unter 10 % und
ohne Laden sendet das Smartphone höchstens 15 Bilder pro Sekunde. Die App zeigt den Zustand, und das Blatt-Symbol in der Leiste
der Seite zeigt ihn dem Betrachter. Ist die Seite verborgen, hält das Smartphone den Encoder an, und der Bildschirm speist ihn
nicht.

<a id="what-to-allow-on-the-phone"></a>

### Was auf dem Smartphone zu erlauben ist

Die App braucht diese Berechtigungen:

| Was | Wofür | Wann |
| --- | --- | --- |
| Den Bildschirm anzeigen | Das Bild.<br>Wählen Sie im Android-Fenster **den gesamten Bildschirm** (nicht eine einzelne App) und dann **Jetzt starten** | Bei jedem Start, weil Android jedes Mal fragt |
| Mikrofon, Benachrichtigungen | Der Ton, den Apps abspielen (Android erteilt ihn als Berechtigung für das Mikrofon).<br>Die Benachrichtigung, dass der Bildschirm gezeigt wird | Einmalig, beim ersten Start |
| Über anderen Apps einblenden | Die Markierungen, die der Betrachter zeichnet | Einmalig. In der App öffnet **Allow** neben **Marks over the screen** die Android-Seite. Schalten Sie dort AdHoc RemoteDesk ein |
| Bedienungshilfen: **AdHoc RemoteDesk: control from the page** | Tippen, Wischen, die Tasten des Smartphones, Eingabe | Einmalig, mit den Schritten unten |
| Zugriff auf alle Dateien | Die Ordner des gesamten Speichers im Dateibereich der Seite. Nur wenn **Files in the page** eingeschaltet ist | Einmalig. In der App öffnet **Allow** neben **All files of the phone** die Android-Seite. Schalten Sie dort AdHoc RemoteDesk ein |

Die App zeigt unter **Finish the setup, once**, was noch nicht erlaubt ist, und blendet diesen Abschnitt aus, wenn alles erlaubt
ist. Manche Smartphones, darunter Xiaomi, schalten die Steuerung aus, wenn eine neue Version der App installiert wird. Dann
erscheint die Zeile wieder: Schalten Sie die Steuerung ein wie beim ersten Mal.

Die App hat zwei Schalter für den Dateibereich der Seite. Beide sind zuerst ausgeschaltet.

| Schalter | Was der Betrachter tun kann, wenn er eingeschaltet ist |
| --- | --- |
| **Files in the page** | Der Betrachter, der das Smartphone steuert, sieht seine Ordner, holt Dateien daraus und legt Dateien darin ab (die Option `--allow browse`). Die App fragt dann nach **Zugriff auf alle Dateien** |
| **Change files in the page** | Der Betrachter kann auch Dateien und Ordner umbenennen, verschieben und kopieren (die Option `--allow modify`). Der Schalter funktioniert nur, wenn **Files in the page** eingeschaltet ist. Schalten Sie **Files in the page** aus, schaltet sich dieser Schalter ebenfalls aus |

Die App kann auf dem Smartphone nicht löschen, weil ein Smartphone keinen Papierkorb hat, den ein Programm nutzen kann, und das Programm nur in einen Papierkorb löscht. Bittet der Betrachter darum, eine Datei zu löschen, behält das Smartphone sie, und die Seite sagt, dass die Datei nicht in den Papierkorb gehen konnte.

Android lässt eine App andere Apps nur als Bedienungshilfe steuern. Jeder Smartphone-Hersteller legt die Liste dieser Dienste an
eine andere Stelle. Um die Steuerung einzuschalten, führt der Benutzer des Remotecomputers diese Schritte auf dem Smartphone aus:

1. Drücken Sie in AdHoc RemoteDesk neben **Control from the page** auf **Turn on**. Android öffnet **Bedienungshilfen**.
2. Scrollen Sie **Bedienungshilfen** bis zum Ende, zur Liste der Dienste installierter Apps. Auf einem Xiaomi-Smartphone ist diese
   Liste **Heruntergeladene Apps** unter **Berechtigungen**:

   ![Die Einstellungen der Bedienungshilfen eines Xiaomi-Smartphones, mit „Heruntergeladene Apps“ am Ende](../android/accessibility.png)

3. Tippen Sie auf **AdHoc RemoteDesk: control from the page**. Schalten Sie **AdHoc RemoteDesk: control from the page verwenden** ein
   und erlauben Sie es in dem Fenster, das sich öffnet. Der Schalter ist dann eingeschaltet:

   ![Der Steuerungsdienst von AdHoc RemoteDesk mit eingeschaltetem Schalter](../android/control-on.png)

   Den Schalter für die Verknüpfung darunter brauchen Sie nicht. Dieser Schalter legt nur eine Schaltfläche für die
   Bedienungshilfen auf den Bildschirm.

4. Ist der Schalter grau und sagt Android, dass die Einstellung eingeschränkt ist, erlauben Sie zuerst die eingeschränkten
   Einstellungen für die App. Android braucht das für eine App, die aus einer Datei installiert wurde. Öffnen Sie **Einstellungen →
   Apps → AdHoc RemoteDesk**, tippen Sie oben rechts auf **⋮**, tippen Sie auf **Eingeschränkte Einstellungen zulassen** und gehen
   Sie zurück zu Schritt 1.

Ist die Liste der Dienste nicht dort, wo Schritt 2 es sagt, suchen Sie sie nach dem Hersteller des Smartphones:

<details>
<summary>Wo jeder Smartphone-Hersteller die Liste der Dienste ablegt</summary>

| Smartphone | Die Liste der Dienste in den Bedienungshilfen |
| --- | --- |
| Xiaomi, Redmi, POCO (HyperOS, MIUI) | Registerkarte **Allgemein**, am Ende: **Berechtigungen → Heruntergeladene Apps** |
| Google Pixel, Motorola, Nokia: Android, wie Google es baut | **Heruntergeladene Apps** (Android 12 und früher: **Installierte Dienste**) |
| Samsung (One UI) | **Installierte Apps** |
| OnePlus, OPPO, realme (OxygenOS, ColorOS) | **Heruntergeladene Apps** |
| vivo (OriginOS, Funtouch OS) | **Installierte Dienste** |
| Honor, Huawei (MagicOS, EMUI) | **Installierte Dienste** |

Der Pfad für Xiaomi ist der Pfad von HyperOS unter Android 16. Die anderen Namen sind so, wie das jeweilige System sie zeigt, und
eine neue Version eines Systems kann sie verschieben.

</details>

Finden Sie eine Einstellung immer noch nicht, nutzen Sie die Suche in den **Einstellungen** (die Lupe oben) mit diesen Wörtern:

| Zu finden | Die Suchwörter |
| --- | --- |
| Der Dienst selbst | AdHoc RemoteDesk |
| Die Liste der Dienste | Heruntergeladene Apps, Installierte Dienste, Installierte Apps |
| Der graue Schalter | Eingeschränkte Einstellungen zulassen |
| Die Markierungen | Über anderen Apps einblenden |

Oder drücken Sie unter der Zeile in der App auf **How on this phone?**. Der Browser des Smartphones sucht dann im Web, wie es geht,
mit dem Hersteller des Smartphones und der Android-Version in den Suchwörtern.

<a id="a-phone-as-your-device"></a>

### Ein Smartphone als Ihr Gerät

Die Seite funktioniert in Chrome auf einem Smartphone oder einem Tablet wie auf einem Computer. Laden Sie `AdHocRemoteDesk.html`
aus dem Release auf das Smartphone herunter, öffnen Sie sie in Chrome und fügen Sie den Verbindungscode des Remotecomputers ein.
Dann arbeiten Ihre Finger so:

| Auf Ihrem Smartphone | Auf dem Remotecomputer |
|:--|:--|
| Tippen, Ziehen, langes Drücken | Berührung unter Windows und unter Linux mit Wayland.<br>Die Maus unter macOS und unter Linux mit X11 |
| Tippen, dann sofort an derselben Stelle berühren und halten | Die rechte Maustaste an dieser Stelle: das Menü zu dem, was das Tippen ausgewählt hat |
| Zwei Finger, die sich gemeinsam bewegen | Ist die Ansicht gezoomt oder bei 1:1, verschieben sie die Ansicht auf Ihrem Smartphone.<br>Ist der ganze Bildschirm im Blick, scrollen sie auf dem Remotecomputer |
| Zwei Finger auseinander oder zusammen | Sie zoomen die Ansicht auf Ihrem Smartphone, nicht auf dem Remotecomputer |
| Ein Finger an einem Rand, wenn die Ansicht bei 1:1 oder gezoomt ist | Die Ansicht bewegt sich in diese Richtung |
| Auf das Feld tippen, ⌨ in der Leiste, dann eingeben | Die Tastatur des Smartphones erscheint und gibt Text dort ein, wo der Remotecomputer seinen Cursor hat. Erneut ⌨ blendet die Tastatur aus.<br>Der Remotebildschirm rückt mit der Tastatur nach oben und behält seine Größe, sodass das Feld, auf das Sie getippt haben, über der Tastatur bleibt.<br>Ein Tippen auf den Bildschirm öffnet die Tastatur nicht |
| ✏️, dann ein Finger | Zeichnet über den Bildschirm des Remotecomputers |
| ⌘ in der Leiste | Zeigt unter der Leiste eine Reihe der Tasten, die ein Smartphone nicht hat: Ctrl, Alt, Shift, Win, Ctrl+Alt+Del, Esc, Tab, Del, die Pfeile, Home, End, PgUp, PgDn, F1-F12, PrtSc |

Die Leiste passt sich dem schmalen Bildschirm an. Die Dateien und das Vollbild sind in ihrem Menü ⋯. Der Griff der Leiste blendet
die Leiste aus, sodass der Remotebildschirm den ganzen Bildschirm des Smartphones füllt.

In der Tastenreihe bleiben Ctrl, Alt, Shift und Win gedrückt, bis zur nächsten Taste. Tippen Sie auf **Ctrl**, dann auf **C** auf
der Tastatur des Smartphones, und der Remotecomputer erhält Ctrl+C. Tippen Sie eine gehaltene Taste erneut an, um sie loszulassen.
Die Reihe scrollt seitwärts für die Tasten nach F1.

<a id="options-of-the-program"></a>
<a id="program-options"></a>

## Programmoptionen

Starten Sie das Programm ohne Optionen (mit einem Doppelklick), fragt es in seinem Fenster nach dem, was es braucht. Es speichert
Ihre Antworten in `adhoc-remotedesk.settings` neben sich. Mit Optionen fragt das Programm nichts, sodass Sie es aus einer
Konsole, einem Skript oder einem Dienst starten können.

| Option | Standard | Was sie bewirkt |
|:--|:--|:--|
| `--listen <address:port>` | `0.0.0.0:8765` | Wo das Programm auf den Wegen ① und ② auf die Seite wartet |
| `--token <token>` | die Variable `RDP_TOKEN`, sonst das Token in `adhoc-remotedesk.settings` | Das Token, das die Seite angeben muss.<br>Hat `adhoc-remotedesk.settings` kein Token, erzeugt das Programm eines und speichert es dort |
| `--key <file>` | `host.key` neben dem Programm | Der Schlüssel des Remotecomputers. Die Seite erkennt den Computer an diesem Schlüssel |
| `--software` | | Windows: Der Prozessor kodiert das Video, auch wenn die Grafikkarte es kann. Das Video ist dann H.264.<br>Ein Bildschirm mit mehr als 4096 Pixeln an einer Seite wird dann in halber Größe gesendet |
| `--gdi` | | Windows: Das Programm kopiert den Bildschirm mit GDI, nicht mit der Duplizierung von DXGI, und der Prozessor kodiert das Video, wie bei `--software`. Es tut das von selbst, wenn die Duplizierung nicht startet (eine virtuelle Maschine ohne Grafikkarte, eine Remotesitzung, ein Treiber ohne sie).<br>GDI ist langsamer: Ein Bildschirm mit 4K oder mehr ergibt weniger Bilder pro Sekunde. Die Variable `RDP_GDI=1` bewirkt dasselbe |
| `--relay <the line of the relay>` | Port `40000` | Weg ③: Das Programm trifft die Seite über dieses Relay mit AdHoc Relay.<br>Geben Sie den Relay-Code in Anführungszeichen an, so wie ihn die Seite von AdHoc Relay auf dem Router kopiert.<br>Die Form des Codes steht unter der Tabelle |
| `--relay-password <16 characters>` | die Variable `RDP_RELAY_PASSWORD` | Das Kennwort oder der Schlüssel des Relays, wenn der Code von `--relay` keines enthält |
| `--forward <port>` oder `--forward <address:port>` | | Nur mit `--relay`.<br>Das Relay führt zu diesem Port des Remotecomputers, etwa `3389` (Remotedesktop von Windows), oder zu einer Adresse:Port in seinem Netzwerk. Es führt nicht zu AdHoc RemoteDesk.<br>Siehe [Das Relay für andere Server](#relay) |
| `--direct` | | Weg ④.<br>Zuerst bittet das Programm den Router, den Port `--listen` zu diesem Computer zu öffnen, für einen Verbindungscode.<br>Öffnet der Router ihn nicht, trifft das Programm die Seite über WebRTC, und Sie fügen den Verbindungscode der Seite in das Fenster des Programms ein.<br>Die ganze Zeit wartet das Programm außerdem an `--listen` auf die Wege ① und ②.<br>Sie können es nicht zusammen mit `--relay` verwenden |
| `--deny <what>` | | Was die Betrachter nicht dürfen, durch Kommas getrennt: `input`, `clipboard`, `files`, `sound`, `microphone`, `privacy`, `restart`.<br>Zum Beispiel `--deny files,restart` |
| `--allow <what>` | | Was die Betrachter nur dürfen, wenn Sie es erlauben, durch Kommas getrennt. Die Namen sind `browse` und `modify`.<br>`browse`: Ein Betrachter, der den Computer steuert, kann seine Laufwerke und Ordner auflisten, einen Ordner erstellen, eine Datei oder einen Ordner daraus holen und den Ordner für die Dateien wählen, die er sendet. Es braucht `files`, sodass `--deny files` es stoppt.<br>`modify`: Der Betrachter kann auch umbenennen, verschieben, kopieren und (in den Papierkorb) löschen, was er sieht. Es braucht `browse`.<br>Das Programm tut das mit den Rechten des Benutzers an der Konsole.<br>Zum Beispiel `--allow browse,modify` |
| `--lang <code>` | die Sprache, die Sie im Menü gewählt haben, sonst die Sprache des Systems | Die Sprache der Texte des Programms: `en`, `zh-CN`, `zh-TW`, `ja`, `ko`, `de`, `fr`, `es`, `pt` oder `it`.<br>`--lang auto` nimmt die Sprache des Systems und nicht die, die Sie im Menü gewählt haben.<br>Das Menü tut dasselbe mit **6** und speichert die Wahl. Die Zeilen der Dateiaktivität bleiben Englisch |
| `--install`, `--uninstall` | | Windows, als Administrator: Erstellt den Dienst, der das Programm mit Windows startet, oder entfernt ihn. Der Dienst übernimmt die Einstellungen aus `adhoc-remotedesk.settings` neben dem Programm. Das Menü tut dasselbe mit **5**, dann **8** ([Start with Windows](#start-with-windows)) |

Der Code von `--relay`:

- Vor dem ersten 👉 steht das Kennwort des Relays oder der Schlüssel eines festen Ports oder eines Benutzers.
- Nach `:` steht der Anfrageport des Relays, wenn er nicht 40000 ist.
- Sie können das 👉 am Ende weglassen.
- Ändert sich die Adresse des Relays, hat der Code 🌐 anstelle des ersten 👉, und das Programm liest die Adresse des Relays:
  - Jeder Teil zwischen zwei 🌐 ist ein Leseschlüssel, 👉, das Relay, bei dem das Programm die Adresse liest, `:` und der Port
    dieses Relays.
  - Nach dem letzten 🌐 steht der Anfrageport des Relays, über das Sie sich verbinden.
- Sie können 👉 als `>` und 🌐 als `@` eingeben.

Beispiele:

```text
adhoc-remotedesk --token MySecretToken2026          a token of your own, not the kept one
adhoc-remotedesk --listen 192.168.1.20:9000         only in the local network, on port 9000
adhoc-remotedesk --relay 'Tr7kQ2xZp4Lm9sWd👉router.example.org:20000👉'                      a relay whose port of requests is 20000
adhoc-remotedesk --relay 'Fx2pL8wNq7Rk3mZa👉router.example.org:40000👉'                      the key of a fixed port of it: the same line at every start
adhoc-remotedesk --relay 'Tr7kQ2xZp4Lm9sWd🌐Rk8mP2qLx3Vb7NtY👉198.51.100.9:40000🌐40000👉'  its address changes: read at 198.51.100.9
```

<a id="safety"></a>

## Sicherheit

**Das Token**

- Nur wer das Token hat, kommt hinein.
- Nach 5 falschen Token hintereinander von einer Adresse lässt der Remotecomputer diese Adresse eine Minute lang nicht mehr hinein.
  Ein richtiges Token löscht den Zähler seiner Adresse. Der Zähler einer Adresse beginnt von vorn, wenn 10 Minuten lang kein
  falsches Token kam. Eine IPv6-Adresse zählt nach ihren ersten 64 Bits (ihrem /64-Netz), weil ein Computer jede Adresse dieses
  Netzes nutzen kann.
- Seiten, die das Programm über WebRTC treffen (Weg ④ mit zwei Verbindungscodes und Weg ③, nachdem die Sitzung auf den direkten
  Weg gewechselt ist), kommen von der eigenen Adresse des Programms und teilen sich daher einen Zähler. Die Grenze für Verbindungen einer Adresse gilt für sie nicht.
- Solange die falschen Token der letzten Minute von allen Adressen zusammen 200 oder mehr sind, lässt der Remotecomputer niemanden hinein.
- Das Programm nimmt höchstens 64 Verbindungen gleichzeitig an, davon 16 von einer Adresse, und 40 neue Verbindungen von einer
  Adresse in 10 Sekunden. Es schließt eine Verbindung, die sich nach 45 Sekunden nicht angemeldet hat.
- Das Programm erzeugt das Token bei seinem ersten Start und speichert es, sodass sich der Verbindungscode nicht ändert. `--token`
  gibt ein anderes Token.
- `adhoc-remotedesk.settings` neben dem Programm speichert das Token als Klartext. Unter Linux und macOS legt das Programm diese
  Datei und die Schlüsseldatei nur für ihren Besitzer an. Mit dem Dienst unter Windows können nur das System und die
  Administratoren sie lesen. In anderen Fällen kann jeder, der den Ordner des Programms lesen kann, das Token lesen.
- Um alle zuvor weitergegebenen Verbindungscodes zu sperren, drücken Sie **5**, dann **9** ([New token](#new-token)).
- Die Verbindungscodes mit dem Token gehen über die Zwischenablage. Ein Verlauf der Zwischenablage (unter Windows **Win+V**) oder
  eine zwischen Geräten geteilte Zwischenablage speichert sie. Die Smartphone-App markiert den Verbindungscode als vertraulich und
  entfernt ihn nach 60 Sekunden.
- Die Seite speichert [Ihre Computer](#your-computers) in ihrem Browser, mit ihren Verbindungscodes und Token. Jeder, der diesen
  Browser nutzt, kann sich mit ihnen verbinden, solange das Programm dort mit demselben Token läuft.
- ✕ neben einem Computer in der Liste lässt die Seite ihn vergessen.

**Der Schlüssel**

- Die Seite prüft den Schlüssel des Remotecomputers.
- Antwortet unter einer Adresse, die die Seite kennt, ein anderer Schlüssel, lehnt die Seite ihn ab, denn dort antwortet vielleicht
  jemand anderes.

**Verschlüsselung**

- Alles zwischen Ihrem Gerät und dem Remotecomputer ist mit [Noise](https://noiseprotocol.org/) verschlüsselt.
- Die Router auf dem Weg und das Relay reichen die Daten weiter, ohne sie zu lesen.

**Das Relay**

- `adhoc-remotedesk.settings` neben dem Programm speichert das Kennwort des Relays als Klartext, abgesehen von der Adresse des
  Relays.
- Diese Datei hat den Schutz, der oben für das Token steht: Jeder, der sie lesen kann, kann dieses Kennwort lesen.
- Das Kennwort oder der Schlüssel des Relays wandert nie über das Netzwerk. Das Programm nennt das Kennwort oder den Schlüssel
  über seine ID und signiert damit.
- Das Programm akzeptiert nur die Antworten, die der Schlüssel signiert hat.
- Das Relay gibt den Treffpunkt-Port nur an die ID des Programms: 8 Zufallsbytes, bei jedem Start neu.
- Das Relay gibt einen festen Port nur an seinen Schlüssel.
- Nur die Adresse, von der das Programm seine Anfrage gesendet hat, kann den Treffpunkt-Port öffnen.
- Wer den Treffpunkt-Port erreicht, braucht trotzdem das Token.
- Mit `--forward` führt das Relay direkt zum genannten Server. Wer den Treffpunkt-Port anwählt, erreicht diesen Server, ohne
  Token von AdHoc RemoteDesk.
- Die eigene Anmeldung dieses Servers ist dann sein einziger Schutz. Siehe [Das Relay für andere Server](#relay).

> [!WARNING]
> Geben Sie dem Server hinter `--forward` eine Anmeldung, die schwer zu erraten ist, denn Leute werden versuchen, sie zu raten.
> Verwenden Sie für den Remotedesktop von Windows ein langes eigenes Kennwort mit 16 Zeichen oder mehr.

**Weg ④**

- Mit einem Verbindungscode öffnet der Router den Port des Programms zum Internet, solange das Programm läuft, wie auf Weg ②.
- Dann kommt nur hinein, wer das Token hat, und der Port schließt sich, wenn das Programm anhält.
- Mit zwei Verbindungscodes trägt die Antwort des Programms das Token, und die Antwort geht nur an die Person, die den
  Verbindungscode gesendet hat.
- Die STUN-Server erfahren die Adressen beider Seiten und nichts weiter.
- Die Daten gehen direkt zwischen beiden Seiten, doppelt verschlüsselt: durch DTLS und durch Noise darin.

**Das Smartphone**

- Die App steuert das Smartphone nur, solange sie seinen Bildschirm zeigt, und nur für den Betrachter mit dem Token.
- Die Bedienungshilfe der App tut nichts anderes.
- Der Benutzer des Remotecomputers kann den Dienst jederzeit in den Einstellungen des Smartphones ausschalten.
- Die App legt den Verbindungscode, der das Token enthält, als vertraulich markiert in die Zwischenablage und entfernt ihn nach
  60 Sekunden, wenn er noch dort ist.
- Nur die App selbst kann das Smartphone dazu bringen, seine Zwischenablage an den Computer zu senden. Keine andere App kann das.
- Die App hält ihren eigenen Ton aus dem Ton heraus, den sie sendet, sodass das Mikrofon der Seite nicht zur Seite zurückkommt.

**Was der Benutzer des Remotecomputers entscheidet**

- Der Benutzer des Remotecomputers legt fest, was Betrachter dürfen ([Einstellungen des Programms](#settings-of-the-program)). Das
  Programm lehnt ab, was ausgeschaltet ist, was auch immer eine Seite verlangt.
- Der Sichtschutz schaltet sich von selbst aus, wenn der Betrachter, der ihn eingeschaltet hat, geht oder nicht mehr steuert.
- Der Dateibereich ist ausgeschaltet, bis der Benutzer des Remotecomputers ihn erlaubt (`--allow browse` oder **0** in den
  Einstellungen). Dann kann ein Betrachter, der den Computer steuert, überall lesen und schreiben, wo es der Benutzer an der
  Konsole kann, und nirgendwo sonst. Mit dem Dienst handelt das Programm als der Benutzer, der an der Konsole angemeldet ist. Ist
  niemand angemeldet, lehnt der Bereich ab.
- Der Bereich zeigt eine Verknüpfung (einen symbolischen Link, eine Junction oder einen anderen Reparsepunkt) an und betritt sie
  nie. Das Programm lehnt einen Pfad ab, der durch eine Verknüpfung führt.
- Das Ändern von Dateien ist ausgeschaltet, bis der Benutzer des Remotecomputers es ebenfalls erlaubt (`--allow modify` oder **m**
  in den Einstellungen). Das Programm überschreibt keine Datei: Ein Name, der schon vorhanden ist, lässt dieses Element
  fehlschlagen. Es ändert nicht die Wurzel eines Laufwerks, die Systemordner, den Ordner des Programms und seine Dateien für
  Schlüssel und Einstellungen. Löschen verschiebt das Element in den Papierkorb und löscht es nie endgültig. Kann der Papierkorb
  das Element nicht aufnehmen, bleibt das Element.
- Das Programm schreibt jede Nutzung des Bereichs als eine Zeile mit der Zeit in sein Fenster: wer was aufgelistet hat, wer was
  geholt hat, wer einen Ordner gewählt hat, wer was geändert hat und jede Ablehnung ([File activity](#file-activity)).

**Der Dienst von Windows**

- Der Dienst führt das Programm als System aus, sodass der Betrachter den Anmeldebildschirm und die Abfragen von Windows (UAC)
  erreicht. Wer den Verbindungscode und sein Token hat, kommt jederzeit hinein, ohne dass jemand am Remotecomputer ist. Halten Sie
  den Verbindungscode privat.
- Der Dienst speichert eine Kopie von `adhoc-remotedesk.settings` in seinem Ordner. Um das Token zu ändern, drücken Sie **5**,
  dann **9**, und schalten Sie den Dienst mit **8** aus und wieder ein. Der Benutzer des Remotecomputers sendet Ihnen dann den
  neuen Verbindungscode.
- Der Dienst speichert `host.key`, `adhoc-remotedesk.settings` und die Datei des Verbindungscodes in seinem Ordner nur für das
  System und die Administratoren. Andere Benutzer des Computers können sie nicht lesen.
- **Admin-Rechte anfordern** startet das Programm erneut als Administrator. Das Programm übergibt das Token und das Kennwort des
  Relays an den neuen Prozess in einer temporären Datei, die der neue Prozess liest und entfernt, und nicht in der Befehlszeile, die
  andere Programme des Computers lesen können.
- **Ctrl+Alt+Del** nutzt die Bibliothek `sas.dll` von Windows. Das Programm lädt sie nur aus dem Ordner `System32`.
- Der Dienst zeigt kein Fenster: Der Benutzer des Remotecomputers sieht keine Meldungen, wer sich verbindet, und keine Zeile der
  Dateiaktivität. Sein Protokoll ist `adhoc-remotedesk-service.log` in `C:\Program Files\AdHoc RemoteDesk`.
- Dateien, die von der Seite aus eingefügt werden, gehen nach `C:\ProgramData\AdHoc RemoteDesk\pasted`, wo jeder Benutzer des
  Computers sie lesen kann. Das Programm behält dort die letzten zwei Einfügungen und entfernt die älteren.

<a id="when-something-goes-wrong"></a>

## Wenn etwas schiefgeht

Stürzt das Programm unter Windows ab, zeigt sein Fenster, was schiefgegangen ist, und bleibt offen, bis Sie **Enter** drücken. Das
Programm schreibt den Bericht außerdem in `adhoc-remotedesk-crash.log` neben dem Programm oder nach `%TEMP%`, wenn es nicht neben
sich schreiben kann. Der Bericht zeigt:

- was fehlgeschlagen ist,
- die Bibliothek, in der es fehlgeschlagen ist,
- die Aufrufe, die dorthin geführt haben.

Ist diese Bibliothek nicht im Ordner des Programms, gehört sie zu Windows oder zu einem anderen Programm, etwa einem VPN oder
einem Virenscanner. Gehört sie nicht zu Windows, schalten Sie das andere Programm aus und starten Sie AdHoc RemoteDesk erneut.
Sagt das Fenster, dass die Bibliothek ein Layered Provider von Winsock (ein LSP) ist, hilft es nicht, das andere Programm
auszuschalten. Führen Sie die Schritte aus, die das Fenster nennt. Hängen Sie die Protokolldatei an, wenn Sie einen Absturz melden.

Die Tabellen unten listen auf, was Sie auf der Seite, im Fenster des Programms und auf einem Smartphone sehen können. Die Seite
zeigt ihre Meldungen unter dem Bild, neben ihren Teilen oder in ihrer Leiste.

**Jeder Weg**

| Die Seite sagt | Warum | Was zu tun ist |
|:--|:--|:--|
| `Der Remotecomputer antwortet nicht` | Die Adresse erreicht den Remotecomputer nicht, oder das Programm läuft dort nicht | Prüfen Sie die Adresse und den Port.<br>Aus einem anderen Netzwerk nutzen Sie Weg ②, ③ oder ④ |
| `Abgelehnt: falsches Token.` | Das Token passt nicht | Kopieren Sie das Token erneut.<br>Für Weg ③ kopieren Sie den ganzen Verbindungscode erneut |
| `Abgelehnt: zu viele falsche Token` | 5 falsche Token hintereinander von Ihrer Adresse oder sehr viele falsche Token von allen Adressen | Warten Sie eine Minute |
| `Abgelehnt: Der Remotecomputer hat die maximale Zahl an Betrachtern erreicht.` | 8 Betrachter sind schon verbunden | Warten Sie, bis ein Betrachter geht |
| `Der Remotecomputer antwortet mit einem anderen Schlüssel` | Der Remotecomputer hat eine neue Schlüsseldatei, oder ein anderer Computer antwortet unter dieser Adresse | Wurde der Schlüssel absichtlich geändert, drücken Sie **Schlüssel dieses Remotecomputers vergessen** |
| `Das ist kein Verbindungscode eines Remotecomputers: …` | Sie haben etwas anderes in das Feld auf dem Pfeil eingefügt | Fügen Sie den ganzen Verbindungscode ein, den das Programm ausgegeben hat, zum Beispiel `192.168.1.20:8765/K7QM2XHP9RTA4WZD8CNE-24NDRCK9` |
| `Das Token fehlt: …` | Das Feld enthält nur die Adresse, ohne `/` und das Token | Fügen Sie den ganzen Verbindungscode ein, den das Programm ausgegeben hat |

**Weg ③**

| Was Sie sehen | Warum | Was zu tun ist |
|:--|:--|:--|
| Die Seite kommt nicht hinein, und das Programm wartet | Der Verbindungscode stammt von einem früheren Start des Programms.<br>Oder der Remotecomputer war eine Minute oder länger im Energiesparmodus, und das Relay hält seinen Port nicht mehr | Der Benutzer des Remotecomputers startet das Programm erneut und sendet den neuen Verbindungscode.<br>Der Benutzer des Remotecomputers schaltet den Energiesparmodus aus |
| Das Programm sagt `AdHoc Relay: no port of meeting from …` | Ein falsches Kennwort oder ein falscher Schlüssel.<br>Oder ein falscher Anfrageport (ein Code eines festen Ports mit eigenem Port darin).<br>Oder das Relay sperrt die Adresse des Remotecomputers nach falschen Schlüsseln | Kopieren Sie den Relay-Code erneut von der Seite von AdHoc Relay auf dem Router, denn sein Kennwort oder Port kann sich ändern.<br>Siehe [AdHoc Relay](https://github.com/AdHoc-Protocol/AdHocRelay#when-something-goes-wrong) |
| Mehrere schnelle Neuverbindungen, danach keine Verbindung | AdHoc Relay sperrt eine Adresse für 10 Minuten nach 5 Verbindungen, die kürzer als 20 Sekunden sind, von derselben Adresse und demselben Port. Mehrere schnelle Neuverbindungen nacheinander können diese Grenze erreichen | Warten Sie 10 Minuten.<br>Oder verwenden Sie einen anderen Weg |

**Weg ④, auf der Seite**

| Die Seite sagt | Warum | Was zu tun ist |
|:--|:--|:--|
| `Direktverbindung: dieses Gerät und der Remotecomputer treffen sich nicht direkt` | Das Netzwerk Ihres Geräts gibt ihm für jede Adresse einen neuen Port, wie es Mobilfunknetze tun. Der Router des Remotecomputers lässt nur herein, was er angefragt hat.<br>Die Seite erkennt das, wenn sie ihren Verbindungscode erstellt, und das Programm erkennt es bei seinem Start, vor dem Treffen | Nutzen Sie Weg ③.<br>Oder verbinden Sie Ihr Gerät mit dem Wi-Fi.<br>Oder leiten Sie am Router des Remotecomputers einen Port an ihn weiter |
| `Direktverbindung: der Remotecomputer hat keine Prüfung beantwortet` | Der Router des Remotecomputers oder eine Firewall auf dem Remotecomputer lässt nichts herein, was der Remotecomputer nicht angefragt hat.<br>Über dieser Meldung zeigt das Protokoll jede Adresse des Remotecomputers, die dorthin gesendeten Prüfungen und die beantworteten Prüfungen | Nutzen Sie Weg ③.<br>Oder leiten Sie am Router des Remotecomputers einen Port an ihn weiter |
| `Direktverbindung: die Prüfungen des Remotecomputers kamen an, keine seiner Antworten` | Etwas zwischen Ihrem Gerät und dem Remotecomputer lässt Datenverkehr nur in einer Richtung durch | Nutzen Sie Weg ③ |
| `Direktverbindung: die Adressen haben sich getroffen, der verschlüsselte Kanal öffnete sich nicht` | Das Programm hat dieses Treffen aufgegeben, weil es gestoppt wurde, 15 Minuten vergangen sind oder die Antwort zu einem früheren Verbindungscode gehört | Drücken Sie **Code erstellen** und senden Sie den neuen Verbindungscode |
| `Diese Antwort gehört zu einem früheren Verbindungscode: …` | Eine Antwort (`rd1a.…`) kam, aber diese Seite hat keinen Verbindungscode erstellt, weil jemand die Seite neu geladen hat, nachdem sie den Verbindungscode erstellt hatte | Drücken Sie **Code erstellen** und senden Sie den neuen Verbindungscode |
| `Die Direktverbindung ist verloren: Erstellen Sie eine neue.` | Die Verbindung von Weg ④ ist abgebrochen | Drücken Sie **Code erstellen** und senden Sie den neuen Verbindungscode |
| Die Statistikzeile auf der Seite endet mit `Zeiger und Ton: Datenstrom` | Der Datagramm-Kanal ist nicht offen. Der Browser unterstützt keine WebRTC-Datenkanäle, oder die Seite und das Programm sind nicht von derselben Version | Verwenden Sie einen Browser, der WebRTC-Datenkanäle unterstützt.<br>Verwenden Sie die Seite, die das Programm liefert.<br>Es geht nichts verloren: Die Sitzung läuft über den Datenstrom |

**Weg ④, im Fenster des Programms**

| Was Sie sehen | Warum | Was zu tun ist |
|:--|:--|:--|
| Das Programm sagt `Not a line of the page` | Etwas anderes wurde in das Fenster des Programms eingefügt | Fügen Sie den ganzen Verbindungscode der Seite ein, `rd1o.…` |
| Das Programm sagt bei seinem Start `None of the 11 public STUN servers answers` oder bei einem Treffen `No public STUN server answered` | Der Remotecomputer erreicht keinen STUN-Server. Er hat kein Internet, oder eine Firewall blockiert UDP | Dann kann nur eine Seite im selben Netzwerk den Remotecomputer treffen.<br>Nutzen Sie Weg ① oder ③ |
| Das Programm zeigt keinen eigenen Verbindungscode und fragt sofort nach dem Verbindungscode der Seite | Der Router spricht kein UPnP, NAT-PMP oder PCP oder hat sie ausgeschaltet.<br>Oder der Router steht hinter dem NAT des Anbieters (CGNAT) oder hinter einem anderen Router | Nutzen Sie [zwei Verbindungscodes](#way-4-two).<br>Oder schalten Sie UPnP in den Einstellungen des Routers ein.<br>Oder nutzen Sie Weg ③ |
| Das Programm sagt `The router gave another port` | Der Router wurde neu gestartet und gab einen neuen Port | Senden Sie den neuen Verbindungscode, den das Programm zeigt |
| Der Internet-Verbindungscode verbindet nicht aus demselben Netzwerk | Der Router reicht Verbindungen zu seiner eigenen Adresse nicht zurück ins Netzwerk | Drücken Sie in diesem Netzwerk auf der Seite **1**.<br>Fügen Sie den Internet-Verbindungscode mit der Adresse des Remotecomputers in diesem Netzwerk und Port 8765 ein: siehe [Ein Verbindungscode](#way-4-one) |
| Das Programm sagt bei seinem Start `The router of this computer is strict` | Das NAT des Routers gibt für jeden Server einen anderen Port | Eine Seite zu Hause oder in einem Büro trifft den Remotecomputer.<br>Ein Smartphone in einem Mobilfunknetz braucht Weg ③ |
| Das Programm sagt bei seinem Start `The router of this computer lets in only what it asked for` | Der Router verwirft Datenverkehr von einer Adresse und einem Port, an die der Remotecomputer nicht gesendet hat. STUN-Server haben, wie das Programm es verlangt hat, von einer anderen ihrer Adressen geantwortet, und nichts kam durch | Dasselbe wie in der Zeile darüber.<br>Eine Seite zu Hause oder in einem Büro trifft den Remotecomputer.<br>Ein Smartphone in einem Mobilfunknetz braucht Weg ③ |
| Das Programm sagt `This page will not meet this computer directly` | Der Router ist wie in den zwei Zeilen darüber, und das Netzwerk der Seite gibt ihr für jede Adresse einen neuen Port | Nutzen Sie Weg ③ oder die Seite im Wi-Fi |

**Die Seite**

| Was Sie sehen | Warum | Was zu tun ist |
|:--|:--|:--|
| Die Seite, die von einer `https://`-Website geöffnet wurde, verbindet nicht | Eine solche Seite kann sich nur mit `wss://` verbinden, aber das Programm spricht `ws://` (es verschlüsselt selbst) | Öffnen Sie die Seite von der Festplatte oder von einer `http://`-Website |
| Die Anmeldung scheitert, und die Seite sagt, dass die Verbindung geschlossen ist | Die Seite und das Programm sind von verschiedenen Versionen, und sie arbeiten nicht zusammen | Verwenden Sie die Seite, die das Programm liefert, denn das Programm liefert seine eigene Seite.<br>Eine gespeicherte Kopie der Seitendatei muss aus derselben Version wie das Programm stammen |
| Eine niedrige Bildrate auf einem großen Bildschirm | Die Grafikkarte des Remotecomputers hat keinen Video-Encoder | Schalten Sie **Anpassen** ein und verkleinern Sie Ihr Fenster |

**Ein Smartphone**

| Was Sie sehen | Warum | Was zu tun ist |
|:--|:--|:--|
| `✋ Das Smartphone lässt noch keine Steuerung zu` | Die Steuerung ist in den Bedienungshilfen des Smartphones ausgeschaltet.<br>Manche Smartphones, darunter Xiaomi, schalten sie aus, wenn eine neue Version der App installiert wird | Der Benutzer des Remotecomputers schaltet sie ein, siehe [Was auf dem Smartphone zu erlauben ist](#what-to-allow-on-the-phone) |
| Der Schalter für die Steuerung ist grau | Android schränkt eine App ein, die aus einer Datei installiert wurde | **Einstellungen → Apps → AdHoc RemoteDesk → ⋮ → Eingeschränkte Einstellungen zulassen**, dann schalten Sie den Schalter ein |
| Die Seite zeigt den Bildschirm des Smartphones nicht mehr | Das Smartphone hat sich gesperrt, oder jemand hat die Anzeige über die Systemleiste beendet. Die Benachrichtigung der App sagt es | Öffnen Sie AdHoc RemoteDesk auf dem Smartphone und drücken Sie erneut **Show this screen** |
| Die Markierungen erscheinen nicht | **Über anderen Apps einblenden** ist für AdHoc RemoteDesk ausgeschaltet | Drücken Sie in der App **Allow** neben **Marks over the screen** |
| Ein eingefügtes Bild erscheint nicht | Die App im Vordergrund nimmt in diesem Feld keine Bilder an | Fügen Sie das Bild in eine App ein, die Bilder annimmt, zum Beispiel einen Messenger oder Notizen |
| Der Bildschirm einer App ist auf der Seite schwarz | Die App verbirgt ihren Bildschirm vor der Aufnahme, zum Beispiel eine Bank-, Zahlungs- oder Kennwort-App | Nichts hilft, denn Android lässt kein Programm diesen Bildschirm sehen |

<a id="limits"></a>

## Grenzen

**Computer**

- Ohne den Dienst kann das Programm den Anmeldebildschirm, Ctrl+Alt+Del oder die Bestätigungen von Windows (UAC) nicht
  erreichen, weil es in der Sitzung des Benutzers des Remotecomputers läuft. Mit dem Dienst ([Start with Windows](#start-with-windows))
  kann es das.
- Den Dienst gibt es nur für Windows. Unter Linux und macOS startet das Programm nicht von selbst mit dem System.
- Der Sichtschutz gibt es nur ab Windows 10, Version 2004.
- Das Programm hält den Computer selbst vom Energiesparmodus ab, solange es läuft. Einen von Hand ausgelösten Energiesparmodus oder
  einen geschlossenen Deckel kann es nicht verhindern: Ein schlafender Computer lässt niemanden hinein, aber Wake-on-LAN kann ihn
  aufwecken.
- Unter Linux kodiert die Grafikkarte das Video, wenn ihr Treiber VA-API anbietet. Ohne VA-API kodiert der Prozessor es, sodass
  ein großer Bildschirm weniger Bilder pro Sekunde erhält. Windows tut dasselbe, wenn die Grafikkarte keinen Video-Encoder hat.
- Unter Windows schaltet das Programm den QuickEdit-Modus seiner Konsole aus, solange es läuft, und schaltet ihn wieder ein, wenn das
  Programm endet. Ein Klick oder eine Auswahl mit der Maus im Fenster hält das Programm daher nicht an.
- Unter Linux mit Wayland bewirkt **Anpassen** nichts, und die Markierungen erscheinen nicht.
- Unter Linux mit X11 und unter macOS arbeitet die Berührung wie die Maus.
- Ihr Mikrofon spielt über die Lautsprecher des Remotecomputers, sodass Programme auf dem Remotecomputer es nicht als Mikrofon
  hören.
- Unter Linux erreicht ein auf dem Remotecomputer kopiertes Bild die Seite innerhalb einer Sekunde, weil das Programm die
  Zwischenablage in Abständen prüft.

**Der Dateibereich: Änderungen**

- Eine Anfrage ändert höchstens 256 Elemente. Ein Betrachter hat jeweils eine Änderung, und eine Änderung, die länger als
  10 Minuten läuft, wird gestoppt.
- Eine Änderung überschreibt nie. Ein Verschieben oder Kopieren in einen Ordner, in dem der Name schon vorhanden ist, schlägt für
  dieses Element fehl.
- Ein Ordner kann nicht in sich selbst gehen. Einer Verknüpfung, einer Junction und einem anderen Reparsepunkt wird nicht gefolgt:
  Das Kopieren eines Ordners, der eine enthält, schlägt fehl, und das Programm entfernt, was es kopiert hatte.
- Ein Verschieben von einem Laufwerk auf ein anderes ist ein Kopieren, eine Prüfung der Anzahl und der Bytes und dann ein Löschen
  der Quelle in den Papierkorb. Lehnt der Papierkorb ab, entfernt das Programm die Kopie, und die Quelle bleibt.
- Unter Windows nutzt Löschen den Papierkorb des Laufwerks des Elements. Das Element muss auf einem festen Laufwerk liegen, sein
  Pfad muss kürzer als 259 Zeichen sein (die anderen Aktionen des Bereichs nehmen Pfade bis zu 4096 Zeichen, siehe unten), der
  Papierkorb muss eingeschaltet sein, und das Element muss in den Papierkorb passen.
  Nach dem Aufruf prüft das Programm, dass das Element weg ist und dass der Papierkorb einen Eintrag dazu hat. Schlägt eine
  Prüfung fehl, ist die Antwort ein Fehlschlag, und das Programm löscht nie endgültig. Die Prüfung funktioniert vielleicht nicht,
  wenn das Programm als Dienst von Windows läuft, weil die Shell von Windows keine Dienste unterstützt.
- Unter Linux, macOS und Android prüft ein Verschieben, das nicht überschreiben darf, zuerst den Namen und verschiebt dann, sodass
  eine Datei, die in diesem Moment von einem anderen Programm erstellt wird, überschrieben werden kann.
- Ein Smartphone hat keinen Papierkorb, daher funktioniert Löschen dort nicht.

**Smartphones**

- Das Smartphone braucht Android 10 oder neuer. Android fragt bei jedem Start nach der Berechtigung, den Bildschirm zu zeigen, und
  beendet die Anzeige, wenn sich das Smartphone sperrt.
- Der Sperrbildschirm und die Systembildschirme, die sich vor den Bedienungshilfen verbergen, nehmen keine Eingabe an. Apps, die
  ihren Bildschirm verbergen, erscheinen schwarz.
- Ein Smartphone hat keinen Zeiger, der schwebt, sodass sich die Maus nur bewegt, solange ihre Taste gedrückt ist. Die Tastatur
  gibt Text ein, nicht Tasten.
- Dateien gehen nicht über die Zwischenablage eines Smartphones, das der Remotecomputer ist: Android hat dort keine Liste von
  Dateien. Nutzen Sie die Dateischaltflächen.

**Überall**

- Der Ton belegt etwa 128 kbit/s, solange etwas spielt, das Mikrofon etwa 32 kbit/s. Stille wird nicht gesendet.
- Die Zwischenablage trägt Text, Bilder (PNG, bis 16 MB) und Dateien.
- Wake-on-LAN braucht einen anderen Computer desselben Netzwerks mit laufendem Programm und eingeschaltetes Wake-on-LAN für die
  Netzwerkkarte des Computers, der aufgeweckt werden soll.
- Der Empfangsordner und **Hier speichern** mit einem Ordner funktionieren nur in Chrome und Edge auf einem Computer. Anderswo
  kommen die Dateien als Downloads, eine nach der anderen.
- Der Hinweis neben dem Zeiger und das Ablegen auf einem Ordner darunter brauchen einen Remotecomputer mit Windows.

**Der Dateibereich: Listen, Namen und Übertragungen**

- Jede Antwort einer Auflistung hat höchstens 500 Einträge, bei langen Namen weniger: Die Namen einer Antwort haben höchstens etwa
  128 KiB. Der Betrachter fragt den nächsten Teil ab, bis die Antwort sagt, dass es keine weiteren gibt.
- Ein Ordner mit mehr als 50 000 Einträgen wird nicht aufgelistet. Eine Auflistung, die länger als 5 Sekunden dauert, wird
  gestoppt.
- Ein Betrachter kann 4 Anfragen zum Auflisten gleichzeitig im Bereich haben, alle Betrachter zusammen 32. Die anderen beantwortet das Programm mit einer Antwort „beschäftigt“, und der Bereich sagt **Der Remotecomputer ist beschäftigt. Versuchen Sie es gleich erneut.**
- Ein Pfad hat höchstens 4096 Zeichen und höchstens 64 Teile. Ein Name hat höchstens 255 Zeichen. Ein Pfad hat `/` zwischen den
  Teilen. Unter Windows beginnt er mit einem Laufwerksbuchstaben, etwa `C:/`. Ein Name mit `<>:"|?*`, ein Name, der mit einem
  Punkt oder einem Leerzeichen endet, und ein Gerätename (etwa `CON` oder `NUL`) sind für den Bereich keine Namen von Dateien.
- Ein Name mit einem Steuerzeichen oder einer Richtungsmarkierung und ein Name mit mehr als 255 Zeichen erscheint mit dem Zeichen �
  anstelle jedes solchen Zeichens. Der Bereich kann diese Datei oder diesen Ordner nicht öffnen.
- Ein aus dem Bereich geholter Ordner und die Dateien eines Einfügens vom Remotecomputer haben höchstens 100 000 Dateien und keine
  Grenze an Bytes: Der Datenträger Ihres Geräts sagt, wann er voll ist. Ein Ordner mit mehr Dateien wird abgelehnt, und ein Einfügen
  von mehr Dateien sendet die ersten 100 000. Der Bereich holt kein ganzes Laufwerk. Eine Gruppe von Dateien geht in einer
  Übertragung, und eine zweite Übertragung kann nicht starten, bis die erste endet.
- Ein neuer Ordner wird mit einem freien Namen erstellt. Ist der Name vergeben, sagt der Bereich es und erstellt nichts.
- Der Bereich beginnt mit den Laufwerken und den Verknüpfungen (Desktop, Downloads, Dokumente, Bilder) des Benutzers an der
  Konsole.

**Die Wege**

- Weg ② funktioniert über mobile Daten selten, weil der Mobilfunkanbieter dem Smartphone keine öffentliche Adresse gibt.
- Weg ③ funktioniert nur mit IPv4, wie AdHoc Relay. Der Remotecomputer darf nicht in den Energiesparmodus gehen (siehe
  [Über AdHoc Relay](#way-3)). Bei einem dynamischen Port ändert sich der Verbindungscode bei jedem Start des Programms: Nur ein
  fester Port behält ihn über einen Neustart.
- Weg ④ mit einem Verbindungscode funktioniert nur mit IPv4 und TCP, am Port von `--listen`. Fragt das Programm den Router über
  UPnP, kann der Router außen einen anderen Port geben, und der Verbindungscode zeigt diesen Port.
- Weg ④ mit zwei Verbindungscodes braucht für jeden Betrachter und nach jedem Abbruch ein neues Paar von Verbindungscodes. Er hat
  kein Relay (TURN), sodass diese Fälle Weg ③ brauchen:
  - zwei symmetrische NATs,
  - ein Smartphone in einem Mobilfunknetz und ein Router, der nur hereinlässt, was er angefragt hat.

<a id="building"></a>

## Erstellen

GitHub baut alles. Jeder Lauf von [`build.yml`](../../.github/workflows/build.yml) erzeugt:

- das Programm für Windows, Linux und macOS, jeweils mit seiner Verschlüsselungsbibliothek daneben,
- das Installationsprogramm für jedes Windows-Programm und das `.deb`-Paket für Debian und Ubuntu,
- `THIRD_PARTY_NOTICES.md` und `SHA256SUMS.txt`, die SHA-256 jeder Datei des Releases,
- die Android-App (`android/`), mit dem Programm als ihrer Bibliothek, für die ABIs arm64-v8a, armeabi-v7a und x86_64,
- die Seite.

Wenn ein Push nach `main` jeden Build besteht, veröffentlicht der Workflow die Ergebnisse als Release der Version in
`host/Cargo.toml` (`v1.0.0`). Eine neue Version erhält ein eigenes Release. Wird dieselbe Version erneut gebaut, ersetzen die neuen
Dateien die Dateien ihres Releases.

So bauen Sie lokal:

```text
cd host
cargo build --release --locked     the program: host/target/release/adhoc-remotedesk

cd viewer
npm ci
npm run build                      the page: viewer/AdHocRemoteDesk.html, one file; viewer.html with viewer.js beside it
npm run pictures                   the pictures of this README: docs/*.svg
```

`--locked` und `npm ci` bauen mit den Versionen in `host/Cargo.lock` und `viewer/package-lock.json` und schlagen fehl, wenn eine
Lock-Datei nicht zu ihrem Manifest passt. Um neuere Versionen zu nehmen, führen Sie `cargo update` in `host` oder `npm update` in
`viewer` aus. Führen Sie dann `node packaging/notices.mjs` im Stammordner des Repositorys aus, um `THIRD_PARTY_NOTICES.md` und
`third-party/` neu zu erzeugen.

Der Build des Programms legt auch die Verschlüsselungsbibliothek neben das Programm. Er nimmt die Datei aus dem Release, dem
`host/adhoc-crypto.lock` vertraut, und prüft die SHA-256 der Datei. Ist der Hash nicht der aufgeführte, hält der Build an und löscht
die Datei. Um einem neueren Release von adhoc-crypto zu vertrauen, prüfen Sie seinen Commit und seine Dateien, tragen Sie seine
Hashes und seinen Commit in `host/adhoc-crypto.lock` ein (der Kopf dieser Datei sagt, wie) und testen Sie den Build auf jedem
System. Drei Umgebungsvariablen ändern das:

| Variable | Was sie bewirkt |
|:--|:--|
| `ADHOC_CRYPTO=off` | Der Build holt keine Bibliothek: Legen Sie Ihre eigene Bibliothek neben das Programm |
| `ADHOC_CRYPTO_URL` | Der Build holt die Bibliothek von dieser Adresse, etwa aus Ihrem eigenen Build. Er prüft die Datei nicht, es sei denn, `ADHOC_CRYPTO_SHA256` gibt den Hash |
| `ADHOC_CRYPTO_SHA256` | Der Hash aus 64 Hexadezimalziffern, den die Datei haben muss, anstelle des Hashes in `host/adhoc-crypto.lock` |

Installieren Sie unter Linux diese Bibliotheken, bevor Sie das Programm bauen:

```text
sudo apt-get install pkg-config clang libclang-dev libpipewire-0.3-dev libspa-0.2-dev libpulse-dev nasm
```

<details>
<summary>Die Android-App und ihre Signatur</summary>

Um die Android-App zu bauen, brauchen Sie das [Android NDK](https://developer.android.com/ndk) und
[cargo-ndk](https://github.com/bbqsrc/cargo-ndk). Die Verschlüsselungsbibliothek stammt aus ihrem eigenen Release und kommt neben
das Programm, unter dem Namen, den die App lädt. Das Skript `packaging/adhoc-crypto.sh` holt die Datei aus dem Release, dem `host/adhoc-crypto.lock` vertraut, und prüft ihre SHA-256:

```text
cd host
cargo ndk -t arm64-v8a --platform 29 rustc --lib --release --crate-type cdylib
cp target/aarch64-linux-android/release/libadhoc_remotedesk.so ../android/src/main/jniLibs/arm64-v8a/
sh ../packaging/adhoc-crypto.sh fetch adhoc-crypto-android-arm64.so ../android/src/main/jniLibs/arm64-v8a/libadhoc-crypto-0.1.so

cd android
gradle assembleRelease             the app: android/build/outputs/apk/release/
```

Der Workflow signiert das Release-APK mit dem Schlüssel aus den Secrets des Repositorys: `ANDROID_KEYSTORE`,
`ANDROID_KEYSTORE_PASSWORD` und `ANDROID_KEY_ALIAS`. Dadurch wird eine neue Version über die vorherige installiert. Ohne diese
Secrets signiert ein Debug-Schlüssel das APK.

</details>

Nachdem Sie die Schlüsseltabelle (`keymap/dom_code_data.inc`) geändert haben, führen Sie `node keymap/gen.mjs` aus.

<details>
<summary>Die Ordner und Dateien</summary>

- [`RemoteDesk.cs`](../../RemoteDesk.cs): die Beschreibung des Protokolls, das das Programm und die Seite verwenden.
- [`host/`](../../host): das Programm, in Rust.
  - `src/relay.rs`: Weg ③, der Relay-Code und was das Programm nach dem Treffen mit einer Verbindung tut. Das Treffen selbst
    steckt in der Laufzeit von AdHoc, in `protocol/lib/network/TCP/relay.rs`.
  - `src/portmap.rs`: Weg ④, der Port des Routers, über UPnP, NAT-PMP und PCP.
  - `src/direct.rs`: Weg ④, WebRTC mit [str0m](https://github.com/algesten/str0m).
- [`viewer/`](../../viewer): die Seite, in TypeScript.
  - `src/direct.ts`: Weg ④.
  - `src/scene.ts`: das Bild der Seite, in einem handgezeichneten Stil mit [Rough.js](https://roughjs.com), mit Text in der
    Schrift [Coming Soon](https://fonts.google.com/specimen/Coming+Soon).
- [`android/`](../../android): die Smartphone-App, in Kotlin. Sie erfasst den Bildschirm und den Ton mit MediaProjection, steuert
  das Smartphone über ihren Bedienungshilfedienst (`ControlService.kt`) und zeichnet die Markierungen über anderen Apps. Das
  Programm ist die Bibliothek der App, `libadhoc_remotedesk.so`, gebaut aus `host/` (`src/android/`).
- [`keymap/`](../../keymap): die Tabelle der Tastaturtasten.
- [`docs/`](../../docs): die Bilder dieser README. `npm run pictures` zeichnet sie aus dem eigenen Code der Seite, sodass sie die
  Seite zeigen, wie sie ist, und sich von selbst bewegen, wie es die Seite tut.

</details>

<a id="generate"></a>

<details>
<summary>Den Protokollcode neu erzeugen</summary>

Nachdem Sie `RemoteDesk.cs` geändert haben, erzeugen Sie den Protokollcode mit AdHocAgent neu:

```text
AdHocAgent RemoteDesk.cs generated
```

AdHocAgent legt den Code nach den Routen in `generated/RemoteDesk.md` in `host/protocol` und `viewer/protocol` ab. In einer
frischen Kopie des Repositorys hat diese Datei noch keine Routen. So fügen Sie sie hinzu:

1. Fügen Sie am Ende der Zeile `Machine` `[](/<folder of the repository>/host/protocol/)` hinzu.
2. Fügen Sie am Ende der Zeile `Viewer` `[](/<folder of the repository>/viewer/protocol/)` hinzu.
3. Schalten Sie in derselben Datei den Schritt rustfmt ein: Ändern Sie sein `regexp-off` in `regexp`.
4. Führen Sie AdHocAgent auf `RemoteDesk.md` aus.

Der Ordner `generated/` bleibt außerhalb des Repositorys, weil seine Pfade zu einem Computer gehören.

</details>

<details>
<summary>Video, Ton und der Web Worker</summary>

Video und Ton nutzen von Hand geschriebenen Code, nicht die erzeugten Packs, damit ein Bild oder ein Paket keinen Speicher
anfordert:

- `Machine.VideoPacket` auf beiden Seiten: `Frame` in `host/src/video.rs` und in `viewer/src/worker/video.ts`.
- `AudioPacket` auf der Seite: `Sound` in `viewer/src/worker/sound.ts`.

Der Codec und die Geschwindigkeit des Videos folgen den Betrachtern:

- `Viewer.Hello.codecs` listet die Codecs auf, die die Seite dekodiert. Für jeden Bildschirm nimmt `host/src/video.rs` den besten
  Codec, den die Encoder der Plattform (`codecs()` in `host/src/<platform>/video.rs`) und alle ihre Betrachter haben.
  `Machine.VideoFormat.codec` sagt der Seite, welchen sie erhält.
- `Congestion` in `host/src/video.rs` legt die Bitrate aus den Umlaufzeiten fest, die die Betrachter melden.
  `Viewer.VideoControl.max_kbps` ist das Limit, das die Schaltfläche **Daten** setzt.

`RemoteDesk.cs` listet diese Packs nach `--` in den Kommentaren der Hosts auf. Das Programm nennt seinen Typ im Block `_allocator`
von `host/protocol/gen/machine.rs`, und ein bearbeiteter Block bleibt erhalten, wenn AdHocAgent den Code erneut erzeugt.

Die Verbindung der Seite läuft in einem Web Worker (`viewer/src/worker/`). Die Seite selbst hält den Bildschirm, die Schaltflächen
und die Eingabe (`viewer/src/*.ts`). `npm run build` legt beide in `viewer.js` und dann `viewer.js` in `AdHocRemoteDesk.html`.

</details>

<a id="license"></a>

## Lizenz

AdHoc RemoteDesk steht unter der [PolyForm Shield License 1.0.0](../../LICENSE).

Sie können es für jeden Zweck verwenden, ändern und an andere weitergeben, außer um ein Produkt anzubieten, das mit ihm konkurriert. Ob Konkurrenz besteht, richtet sich nach der Funktion: Ein Produkt, das dieselbe Arbeit leistet, konkurriert, auch wenn es kostenlos ist.

Die Protokoll-Laufzeitbibliothek in `host/protocol/lib` und `viewer/protocol/lib` hat dieselbe Lizenz. Für den Code, den AdHoc erzeugt hat (die Ordner `gen`), gibt es keine Einschränkung. Die Teile von Drittanbietern behalten ihre eigenen Lizenzen.

Software von Drittanbietern im Programm, auf der Seite und in der App, und ihre Lizenzen: [THIRD_PARTY_NOTICES.md](../../THIRD_PARTY_NOTICES.md).
