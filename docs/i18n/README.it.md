# AdHoc RemoteDesk

<p align="center">
<a href="../../README.md">English</a> ·
<a href="README.zh-CN.md">简体中文</a> ·
<a href="README.zh-TW.md">繁體中文</a> ·
<a href="README.ja.md">日本語</a> ·
<a href="README.ko.md">한국어</a> ·
<a href="README.de.md">Deutsch</a> ·
<a href="README.fr.md">Français</a> ·
<a href="README.es.md">Español</a> ·
<a href="README.pt.md">Português</a> ·
<b>Italiano</b>
</p>

Vedere e controllare un computer o un telefono da un browser. Il computer remoto può avere Windows, Linux, macOS o Android. Dal proprio
lato non si installa nulla: la pagina funziona in Chrome o Edge, su un computer, un tablet o un telefono. La connessione è cifrata
end-to-end.

AdHoc RemoteDesk è un TeamViewer o un AnyDesk tutto proprio. Offre lo stesso aiuto a distanza, ma nessuna azienda sta nel mezzo.
Il computer remoto esegue un programma (un telefono esegue un'app) e si apre una pagina. La pagina e il programma si trovano da
soli: nella stessa rete, via Internet, tramite un relay proprio oppure direttamente.

| | TeamViewer, AnyDesk e simili | AdHoc RemoteDesk |
|:--|:--|:--|
| Chi mette in contatto | i server dell'azienda, con l'ID del dispositivo | nessuno: la pagina e il programma si incontrano direttamente, oppure tramite un relay gestito da chi lo usa |
| Cosa serve per connettersi | un ID e una password del loro servizio | il codice che il programma stampa, con il token al suo interno |
| Sul proprio dispositivo | la loro applicazione | una pagina in Chrome o Edge, su un computer o un telefono: un solo file, `AdHocRemoteDesk.html` |

Nell'immagine, il proprio dispositivo e il computer remoto si trovano ciascuno dietro un router. Lo schermo, l'audio, gli appunti e i file
arrivano al proprio dispositivo, mentre tastiera, mouse, tocco e microfono vanno al computer remoto.

![Si vede e si controlla il computer remoto da un browser, via Internet](../overview.svg)

> [!IMPORTANT]
> **AdHoc RemoteDesk è realizzato con [AdHoc](https://github.com/AdHoc-Protocol/AdHoc-protocol), un generatore di codice di rete.
> Senza AdHoc questo progetto non esisterebbe.**
>
> Un file C# di circa 780 righe, [`RemoteDesk.cs`](../../RemoteDesk.cs) nella radice del repository, descrive l'intero livello
> di rete. Da questo file AdHoc genera circa 79 000 righe di codice di rete in Rust e TypeScript.
>
> **Chiunque può estendere il protocollo e aggiungere qualsiasi funzione in circa cinque minuti.** Vedere [Realizzato con AdHoc](#built-with-adhoc).

## Cosa fa

- **Vedere e controllare.** Si vede lo schermo e si usano tastiera, mouse e tocco con un massimo di dieci dita. Si vede uno
  schermo grande pixel per pixel, oppure lo si ingrandisce con due dita.
- **Audio in entrambe le direzioni.** Il proprio dispositivo riproduce l'audio del computer remoto, e gli altoparlanti del computer
  remoto riproducono il proprio microfono. L'audio è compresso (Opus), quindi è nitido anche via Internet.
- **Appunti in entrambe le direzioni.** Copiare testo, un'immagine o file da un lato e incollarli dall'altro.
- **File in entrambe le direzioni.** Inviare file al computer remoto, oppure lasciare che l'utente remoto scelga un file per sé.
- **Nessuno necessario sul posto.** Il programma può avviarsi con Windows come servizio. Così ci si connette dopo un riavvio, alla
  schermata di accesso e nelle richieste di Windows (UAC), senza nessuno al computer remoto.
- **Riavvio e riattivazione.** Riavviare il computer remoto dalla pagina e riconnettersi quando è di nuovo disponibile. Riattivare un
  computer in stop tramite un altro computer della sua rete (Wake-on-LAN).
- **Privacy.** Lo schermo del computer remoto diventa nero per chi si trova lì, e il suo mouse e la sua tastiera non fanno nulla,
  mentre si lavora (Windows).
- **Decide l'utente remoto.** L'utente remoto sceglie che cosa possono fare i visualizzatori: controllo, appunti, file, audio,
  microfono, privacy, riavvio.
- **Disegnare sullo schermo.** Mostrare all'utente remoto dove toccare, invece di spiegarlo. Le linee, i cerchi e le frecce
  svaniscono da soli.
- **Più visualizzatori insieme.** Fino a 8 visualizzatori possono connettersi a un computer, e uno solo lo controlla. Una pagina
  contiene più computer: in schede, in mosaico, fluttuanti, oppure ciascuno nella propria finestra.
- **Telefoni, in entrambi i sensi.** Un telefono Android è un computer remoto come gli altri. Lo si vede e lo si controlla, con i
  suoi pulsanti Indietro, Home e App recenti. Un telefono può anche essere il proprio dispositivo: la pagina nel suo browser
  controlla un computer. Una riga di tasti offre i tasti che un telefono non ha (Ctrl, Alt, Win, Esc, F1-F12).
- **Nessuna azienda nel mezzo.** La pagina e il programma si incontrano direttamente, oppure tramite un relay proprio. Tutti i dati
  tra i due sono cifrati ([Noise](https://noiseprotocol.org/)), ed entra solo chi ha il token.
- **Il codice con la fotocamera.** Il programma mostra il suo codice anche come codice QR. La pagina su un telefono legge il
  codice con la fotocamera e conserva il computer con un nome scelto. La volta successiva basta una pressione per riconnettersi.
- **Un relay anche per altri server.** Sul metodo ③, il relay può condurre a Desktop remoto di Windows, SSH o a qualsiasi altra
  porta, invece che ad AdHoc RemoteDesk. Allora ci si connette con il programma proprio di ciascun server.

<a id="built-with-adhoc"></a>

## Realizzato con AdHoc

AdHoc RemoteDesk esiste grazie ad [AdHoc](https://github.com/AdHoc-Protocol/AdHoc-protocol). AdHoc è un generatore di codice
per protocolli binari. Si descrive il livello di rete di un intero sistema in un solo file C#. Poi AdHoc genera il codice di rete
nei linguaggi scelti.

AdHoc RemoteDesk ha un file di questo tipo, [`RemoteDesk.cs`](../../RemoteDesk.cs). Descrive il programma, la pagina, ogni messaggio
tra i due e l'ordine della sessione. Da questo file AdHoc genera:

- il codice di rete del programma in Rust (l'app Android usa lo stesso codice),
- il codice di rete della pagina in TypeScript,
- i messaggi binari, piccoli sulla rete e identici byte per byte su entrambi i lati,
- la cifratura: l'handshake Noise XX, la verifica della chiave e il token,
- il trasporto: WebSocket, TCP e l'incontro presso AdHoc Relay.

**Leggere la descrizione del protocollo: [`RemoteDesk.cs`](../../RemoteDesk.cs).** Si trova nella radice del repository. I suoi
commenti spiegano ogni parte, quindi si può leggere anche senza conoscere AdHoc.

**Poi confrontarla con il codice generato.** Aprire la descrizione e il codice generato affiancati. Ogni pacchetto (pack) della
descrizione diventa una struct in Rust e una classe in TypeScript, con gli stessi campi e gli stessi commenti:

| In `RemoteDesk.cs` | In Rust, per il programma | In TypeScript, per la pagina |
|:--|:--|:--|
| Il pack `Viewer.Hello`, l'accesso | [`viewer_hello.rs`](../../host/protocol/gen/__/viewer_hello.rs) | [`Viewer_Hello.ts`](../../viewer/protocol/gen/__/Viewer_Hello.ts) |
| Tutti i pack | [`host/protocol/gen/__/`](../../host/protocol/gen/__/) | [`viewer/protocol/gen/__/`](../../viewer/protocol/gen/__/) |
| La connessione `Session` e i suoi stati | [`host/protocol/gen/session/`](../../host/protocol/gen/session/) | [`viewer/protocol/gen/Session/`](../../viewer/protocol/gen/Session/) |
| Il runtime di AdHoc: socket, WebSocket, Noise, il relay | [`host/protocol/lib/`](../../host/protocol/lib/), [`host/src/lib_extra/`](../../host/src/lib_extra/) | [`viewer/protocol/lib/`](../../viewer/protocol/lib/) |

| Parte | Righe | Chi la scrive |
|:--|--:|:--|
| `RemoteDesk.cs`, la descrizione del livello di rete, con i suoi commenti | circa 780 | una persona |
| Il codice di rete in Rust e TypeScript | circa 79 000 | AdHoc |
| Lo schermo, l'audio, l'input e la pagina | circa 25 000 | una persona |

Senza AdHoc, una persona scrive due volte il codice di rete, in Rust e in TypeScript. Poi deve mantenere i due allineati a ogni
modifica, perché un solo byte sbagliato interrompe la connessione. Con AdHoc, una modifica è di poche righe nella descrizione, e
AdHoc genera di nuovo il codice per entrambi i lati.

### Aggiungere una funzione in cinque minuti

Chiunque può estendere il protocollo e aggiungere la funzione che serve, in circa cinque minuti. Non si scrive a mano alcun codice
di rete. Ad esempio, questi sono tutti i passaggi per permettere alla pagina di inviare una breve nota al programma:

1. **In [`RemoteDesk.cs`](../../RemoteDesk.cs)**, aggiungere una classe per il messaggio al lato che lo invia. La nota la invia
   la pagina, quindi la classe va in `Viewer`:

   ```csharp
   public class Note { [D(+256)] string text; }
   ```

2. **Nello stesso file**, aggiungere il nome `Viewer.Note` all'elenco dello stato di sessione `Working`. Così la pagina può inviare
   il messaggio mentre la sessione è aperta.
3. **Generare di nuovo il codice** con AdHocAgent: vedere [Generare di nuovo il codice del protocollo](#generate). AdHoc scrive il nuovo codice
   per entrambi i lati.
4. **Inviare il messaggio da un lato e riceverlo dall'altro.** La pagina chiama `send_Viewer_Note`. Il programma aggiunge il suo
   gestore a `on_receive_d::Viewer_Note`.

Il messaggio viaggia in binario e cifrato, ed entrambi i lati ne controllano la dimensione (al massimo 256 caratteri in `text`).

**Si sta costruendo un programma in rete proprio?** Descrivere il suo livello di rete in un solo file e lasciare che
[AdHoc](https://github.com/AdHoc-Protocol/AdHoc-protocol) scriva il codice.

## Indice

| Sezione | Cosa contiene |
|:--|:--|
| [Avvio rapido](#quick-start) | Scaricare e installare.<br>Controllare un computer, un telefono, oppure da un telefono |
| [Il primo avvio](#the-first-start) | Cosa consente l'utente remoto al primo avvio, su ogni sistema |
| [Impostazioni del programma](#settings-of-the-program) | Cosa possono fare i visualizzatori.<br>Start with Windows: connettersi senza nessuno sul posto |
| [Come connettersi](#how-to-connect) | Qual è il metodo giusto.<br>Ogni metodo passo per passo, con immagini |
| [Quando ci si connette](#when-you-connect) | Cifratura, chiave, token |
| [I propri computer](#your-computers) | Il telefono legge il codice QR del codice.<br>La pagina conserva i computer per nome: una pressione e ci si connette |
| [In una sessione](#in-a-session) | La barra, il disegno, più visualizzatori, più computer |
| [Android](#android) | Un telefono come computer remoto, che cosa consentire su di esso, un telefono come proprio dispositivo |
| [Opzioni del programma](#program-options) | Opzioni per una console, uno script o un servizio |
| [Sicurezza](#safety) | Chi può entrare e che cosa è conservato dove |
| [Quando qualcosa non va](#when-something-goes-wrong) | Cosa dicono la pagina e il programma, e che cosa fare |
| [Limiti](#limits) | Che cosa non funziona, e dove |
| [Compilazione](#building) | Per gli sviluppatori |
| [Licenza](#license) | La licenza del prodotto |

<a id="quick-start"></a>

## Avvio rapido

<a id="download"></a>

### Download

Scaricare i file che servono dall'[ultima release](https://github.com/AdHoc-Protocol/AdHocRemoteDesk/releases/latest):

| Per | File |
|:--|:--|
| Il computer remoto con Windows | [`adhoc-remotedesk-windows-x64.zip`](https://github.com/AdHoc-Protocol/AdHocRemoteDesk/releases/latest/download/adhoc-remotedesk-windows-x64.zip) |
| Il computer remoto con Windows a 32 bit | [`adhoc-remotedesk-windows-x86.zip`](https://github.com/AdHoc-Protocol/AdHocRemoteDesk/releases/latest/download/adhoc-remotedesk-windows-x86.zip) |
| Il computer remoto con Windows su ARM | [`adhoc-remotedesk-windows-arm64.zip`](https://github.com/AdHoc-Protocol/AdHocRemoteDesk/releases/latest/download/adhoc-remotedesk-windows-arm64.zip) |
| Il computer remoto con Linux | [`adhoc-remotedesk-linux-x64.tar.gz`](https://github.com/AdHoc-Protocol/AdHocRemoteDesk/releases/latest/download/adhoc-remotedesk-linux-x64.tar.gz) |
| Il computer remoto con macOS, Apple silicon | [`adhoc-remotedesk-macos-arm64.tar.gz`](https://github.com/AdHoc-Protocol/AdHocRemoteDesk/releases/latest/download/adhoc-remotedesk-macos-arm64.tar.gz) |
| Il computer remoto con macOS, Intel | [`adhoc-remotedesk-macos-x64.tar.gz`](https://github.com/AdHoc-Protocol/AdHocRemoteDesk/releases/latest/download/adhoc-remotedesk-macos-x64.tar.gz) |
| Il telefono o tablet remoto con Android 10 o successivo | [`AdHocRemoteDesk.apk`](https://github.com/AdHoc-Protocol/AdHocRemoteDesk/releases/latest/download/AdHocRemoteDesk.apk) |
| Il proprio dispositivo: un computer, un tablet, un telefono | [`AdHocRemoteDesk.html`](https://github.com/AdHoc-Protocol/AdHocRemoteDesk/releases/latest/download/AdHocRemoteDesk.html): la pagina, in un solo file |

Decomprimere il programma in una cartella a sé. La libreria di cifratura accanto al programma ne fa parte, quindi non spostarla
altrove. La versione pubblicata contiene anche `SHA256SUMS.txt`, con lo SHA-256 di ogni file, per controllare un download. Si possono
anche compilare tutti i file da sé, vedere [Compilazione](#building).

Serve solo Desktop remoto di Windows, SSH o un'altra porta tramite un relay, senza AdHoc RemoteDesk? Allora bastano i piccoli script di
[AdHoc Relay](https://github.com/AdHoc-Protocol/AdHocRelay#any-port-of-the-server), e non si installa nient'altro. Anche il
programma `adhoc-remotedesk` può fare lo stesso: vedere [Il relay per altri server](#relay).

<a id="macos-not-opened"></a>
Su macOS, `adhoc-remotedesk` scaricato con un browser non si avvia con un doppio clic: macOS mostra **"adhoc-remotedesk" Not Opened: Apple could not verify "adhoc-remotedesk" is free of malware**.

<details>
<summary>macOS: come avviare il programma</summary>

Il browser contrassegna ogni file che scarica. macOS apre un programma contrassegnato solo se è firmato con un Apple Developer ID.
Ma `adhoc-remotedesk` non è firmato.

Il modo più semplice è scaricare il programma con Terminale, non con un browser. `curl` non contrassegna ciò che scarica, quindi
macOS non blocca il programma. Una sola riga scarica il programma, lo decomprime e lo avvia:

- Apple silicon (M1, M2 e successivi):

  ```bash
  mkdir -p ~/adhoc-remotedesk && cd ~/adhoc-remotedesk && curl -L https://github.com/AdHoc-Protocol/AdHocRemoteDesk/releases/latest/download/adhoc-remotedesk-macos-arm64.tar.gz | tar -xz && ./adhoc-remotedesk
  ```

- Intel:

  ```bash
  mkdir -p ~/adhoc-remotedesk && cd ~/adhoc-remotedesk && curl -L https://github.com/AdHoc-Protocol/AdHocRemoteDesk/releases/latest/download/adhoc-remotedesk-macos-x64.tar.gz | tar -xz && ./adhoc-remotedesk
  ```

Per avviare il programma la volta successiva, digitare `~/adhoc-remotedesk/adhoc-remotedesk` in Terminale. Oppure fare doppio clic su
`adhoc-remotedesk` nella cartella `adhoc-remotedesk` della propria cartella home. La stessa riga eseguita di nuovo aggiorna il programma
all'ultima versione.

Se il programma è già stato scaricato con un browser, premere **Done** nel messaggio. Poi usare uno di questi metodi:

- Rimuovere il contrassegno dalla cartella del programma. Così il contrassegno viene tolto subito dal programma e dalla sua libreria.
  In Terminale, digitare `xattr -dr com.apple.quarantine ` con uno spazio alla fine, trascinare la cartella del programma nella
  finestra e premere **Return**:

  ```bash
  xattr -dr com.apple.quarantine ~/Downloads/adhoc-remotedesk-macos-arm64
  ```

- Oppure, senza Terminale, aprire Impostazioni di Sistema > Privacy e sicurezza. In fondo, alla voce **"adhoc-remotedesk" was blocked**,
  premere **Open Anyway** e digitare la propria password. Poi macOS può bloccare allo stesso modo la libreria di cifratura: ripetere
  lo stesso passaggio per la libreria.

❌ Sulle versioni recenti di macOS, un clic destro e **Apri** non fa più passare un programma.

</details>

### Installazione

I file di [Download](#download) funzionano così come sono, quindi un programma di installazione non serve. Ogni sistema ha anche
un programma di installazione o uno script che mette il programma al suo posto e lo avvia con la propria sessione. I loro
sorgenti sono nella cartella [`packaging`](../../packaging).

**Windows.** Scaricare `adhoc-remotedesk-windows-x64-setup.exe` ed eseguirlo come amministratore. Per Windows a 32 bit, usare
`adhoc-remotedesk-windows-x86-setup.exe`. Per Windows su ARM, usare `adhoc-remotedesk-windows-arm64-setup.exe`. Il programma di
installazione non è firmato, quindi SmartScreen può mostrare **Windows protected your PC**: premere **More info**, poi **Run anyway**.
Il programma di installazione:

- copia il programma e la sua libreria in `C:\Program Files\AdHoc RemoteDesk` e aggiunge una voce al menu Start. La voce chiede i
  diritti di amministratore a ogni avvio, perché il programma conserva la sua chiave accanto a sé;
- aggiunge una regola di Windows Firewall per la porta TCP e UDP `8765` sulle reti private e di dominio. Windows chiede del firewall solo quando
  un utente avvia il programma. Un servizio non riceve alcuna domanda, quindi ha bisogno della regola;
- su richiesta, crea il servizio ([Start with Windows](#start-with-windows)).

Il programma di disinstallazione rimuove il programma, il servizio e la regola. Conserva la chiave e le impostazioni. Premere **Yes**
quando chiede se eliminare anche queste. Per cambiare la porta della regola, eseguire `firewall.ps1` dalla cartella del programma
come amministratore, ad esempio `powershell -ExecutionPolicy Bypass -File firewall.ps1 -Action Add -Port 9000`.

Per un'installazione o una disinstallazione silenziosa, usare queste opzioni. `/TASKS` indica le attività da eseguire: `firewall`,
`service`, `elevate`, `desktopicon`.

```text
adhoc-remotedesk-windows-x64-setup.exe /VERYSILENT /SUPPRESSMSGBOXES /NORESTART /TASKS="firewall,service"
"C:\Program Files\AdHoc RemoteDesk\unins000.exe" /VERYSILENT /SUPPRESSMSGBOXES /NORESTART /PURGE
```

`/PURGE` elimina anche la chiave e le impostazioni. Non usare `/DIR`: il servizio viene sempre eseguito da
`C:\Program Files\AdHoc RemoteDesk`.

**Linux.** Su Debian e Ubuntu, scaricare `adhoc-remotedesk-linux-x64.deb` e installarlo. Poi avviare il programma, oppure attivare
il suo servizio:

```bash
sudo apt install ./adhoc-remotedesk-linux-x64.deb
adhoc-remotedesk
systemctl --user enable --now adhoc-remotedesk
```

Il servizio è un servizio dell'utente, non del sistema. Si avvia con la propria sessione grafica, perché il programma acquisisce lo
schermo e l'input di quella sessione. Un servizio di sistema non ha una sessione e non può farlo. Su un computer dove non c'è nessuno,
attivare l'accesso automatico del desktop. Il codice da comunicare si trova in `journalctl --user -u adhoc-remotedesk`. Mettere le
[opzioni](#program-options) in `~/.config/adhoc-remotedesk/options`, su una sola riga, ad esempio
`ADHOC_OPTIONS=--relay Tr7kQ2xZp4Lm9sWd>router.example.org:40000>`. Il programma conserva la sua chiave e le sue impostazioni in
`~/.local/share/adhoc-remotedesk`. Per altre distribuzioni, decomprimere `adhoc-remotedesk-linux-x64.tar.gz` ed eseguire `./install.sh`
nella sua cartella. Installa per l'utente corrente, o per tutti gli utenti con `sudo`. Attiva il servizio solo con `--enable`.

**macOS.** Decomprimere `adhoc-remotedesk-macos-arm64.tar.gz` (oppure `-x64`, per Intel) ed eseguire `./install.sh` nella sua cartella.
Mette il programma in `~/Library/Application Support/AdHoc RemoteDesk` e aggiunge un agente che si avvia all'accesso. Avvia
l'agente solo con `--enable`. Il primo avvio richiede i permessi di
[Il primo avvio](#the-first-start): **Screen Recording** e **Accessibility**.

### Controllare un computer

Questi passaggi permettono di connettersi quando il computer remoto e il proprio dispositivo sono nella stessa casa o nello stesso ufficio.

1. **Sul computer remoto**, fare doppio clic su `adhoc-remotedesk` (`adhoc-remotedesk.exe` su Windows). Il programma apre la sua finestra
   e chiede come ci si connetterà.
2. **Sul computer remoto**, premere il numero del metodo: **1** per la stessa casa o lo stesso ufficio. Il tasto da solo è la risposta,
   quindi non premere **Invio** dopo di esso.

   ```text
    🧭 How will the viewer reach this computer?

       1  🏠  From this network   the same home or office
       2  🌍  From the internet   this computer or its router has a public address
       3  🤝  Relay               AdHoc Relay on a router of yours
       4  ⚡  Direct              nothing to set up

    Press 1, 2, 3 or 4 › 1  🏠 From this network
   ```

   Il programma mostra il codice in una cornice e lo mette negli appunti. Il codice contiene tutto ciò che serve alla pagina:
   l'indirizzo, la porta e, dopo `/`, il token.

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

3. **Sul computer remoto**, incollare il codice in un messaggio e inviarlo a chi si connette.
4. **Sul proprio dispositivo**, aprire `AdHocRemoteDesk.html` in Chrome o Edge.
5. **Sul proprio dispositivo**, premere il numero che è stato premuto sul computer remoto, qui **1**.
6. **Sul proprio dispositivo**, incollare il codice, così come è arrivato, nel campo sulla freccia che parte dal computer remoto. Questo campo ha
   l'etichetta **Il suo codice arriva qui: incollarlo**.

   La pagina si connette subito, senza altre pressioni. Un codice digitato a mano si connette quando si preme **Invio**.

Dopo aver incollato il codice, la pagina si presenta così:

![Metodo 1 nella pagina: il codice è incollato e la pagina raggiunge il computer remoto nella stessa rete](../page-1-ready.svg)

L'immagine mostra che cosa accade con il metodo scelto. Disegna il proprio computer, il computer remoto, i loro router e ciò che sta
in mezzo: una casa per una sola rete, o una nuvola per Internet. I colori mostrano lo stato di ogni parte:

- **Arancione**: la pagina aspetta questa parte.
- **Blu**: questa parte è in corso, e una luce corre lungo il suo percorso.
- **Verde**: questa parte è completata, e impulsi corrono in entrambe le direzioni lungo il suo percorso.
- **Pallido**: questa parte si è interrotta, e il suo impulso si ferma. Le parole accanto dicono che cosa controllare.

I metodi ②, ③ e ④ in [Come connettersi](#how-to-connect) mostrano le loro immagini. Nella pagina, sotto l'immagine, **Cosa succede, in dettaglio**
apre il registro di ogni passaggio: gli indirizzi, i tempi e le risposte dei server STUN.

❌ L'indirizzo da solo non basta, perché senza il token il computer remoto non lascia entrare nessuno. Inviare l'intero codice, oppure
sia l'indirizzo sia il token.

La finestra del programma ricorda la risposta data, quindi la volta successiva basta **Invio**. Con il metodo ③ si incolla il codice del
relay una sola volta: l'unico codice che la pagina di AdHoc Relay copia, ad esempio `Tr7kQ2xZp4Lm9sWd👉router.example.org:40000👉`. Dopo,
il programma lo propone di nuovo. Il programma conserva ciò che ricorda in `adhoc-remotedesk.settings`, accanto al programma. La
finestra resta aperta finché il programma è in esecuzione, e chiudere la finestra arresta il programma.

Questo è tutto quando i due sono nella stessa casa o nello stesso ufficio. Da un'altra rete, vedere [Come connettersi](#how-to-connect), che spiega
quattro metodi.

### Controllare un telefono

1. **Sul telefono**, installare `AdHocRemoteDesk.apk` e aprirlo. Android chiede una volta di consentire le app da questa origine.
2. **Sul telefono**, scegliere il metodo, come su un computer, e premere **Show this screen**.
3. **Sul telefono**, nella finestra di Android, scegliere **l'intero schermo**, poi premere **Start**.
4. **Sul telefono**, inviare il codice a chi si connette. Il codice è subito negli appunti del telefono, e **Share** sotto il
   codice lo passa a un'app di messaggistica.
5. **Sul proprio dispositivo**, aprire la pagina, premere il numero del metodo e incollare il codice. Si vede lo schermo del telefono.
6. **Sul telefono, una volta**, l'utente remoto consente due cose nelle impostazioni del telefono. Poi si può controllare il telefono e disegnare
   sopra di esso. Vedere [Che cosa consentire sul telefono](#what-to-allow-on-the-phone).

### Controllare da un telefono

Aprire `AdHocRemoteDesk.html` in Chrome sul proprio telefono o tablet e incollare il codice del computer remoto, come su un computer.

Se ci si trova accanto al computer remoto, il telefono può leggere il codice con la fotocamera:

1. **Sul proprio telefono**, premere **📷 Scansiona** accanto al campo del codice.
2. **Sul proprio telefono**, puntare la fotocamera sul codice QR che il programma mostra sotto il suo codice.
3. **Sul proprio telefono**, la pagina chiede **Quale computer è?**: digitare un nome. La pagina conserva il computer con questo nome, vedere
   [I propri computer](#your-computers).

Su un telefono, la barra si adatta allo schermo stretto, le dita funzionano come tocco e due dita eseguono lo zoom. Vedere
[Un telefono come proprio dispositivo](#a-phone-as-your-device).

<a id="the-first-start"></a>

## Il primo avvio

Su alcuni sistemi, l'utente remoto deve consentire la condivisione dello schermo al primo avvio. Android lo chiede di nuovo a ogni avvio:

| Sistema del computer remoto | Che cosa fa l'utente remoto |
|:--|:--|
| Windows | Niente.<br>Quando Windows chiede se `adhoc-remotedesk` può ricevere connessioni, lo consente |
| Linux con X11 | Niente |
| Linux con Wayland | Consente la condivisione dello schermo e dell'input nella finestra di dialogo del desktop.<br>Il programma ricorda la risposta |
| macOS | Attiva **Screen Recording** e **Accessibility** per il programma in Impostazioni di Sistema > Privacy e sicurezza.<br>Poi avvia di nuovo il programma |
| Android | Consente di mostrare lo schermo a ogni avvio, perché Android lo chiede ogni volta.<br>Una sola volta: attiva il controllo nelle impostazioni di accessibilità e consente all'app di mostrarsi sopra le altre app per i segni che si disegnano |

<a id="settings-of-the-program"></a>

## Impostazioni del programma

Nella finestra del programma, alla prima domanda, premere **5** per le impostazioni. Premere un numero per attivare o disattivare una voce, oppure
**9** per un nuovo token. Premere **Invio** per tornare indietro. Il programma conserva le impostazioni e il token in `adhoc-remotedesk.settings`,
accanto al programma.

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

**What the viewer may do (1-7).** Ciò che l'utente remoto disattiva (⛔), il programma lo rifiuta e la pagina non lo offre. Con **1**
disattivato, si può solo guardare. Da una console o da uno script, `--deny` fa lo stesso (vedere [Opzioni del programma](#program-options)).
Se è un servizio a eseguire il programma, una modifica viene recepita quando si disattiva e si riattiva il servizio con **8**.

**Browse (0).** Questa voce è disattivata all'inizio. Quando è attiva, un visualizzatore che controlla il computer può usare il pannello
dei file della pagina: apre i dischi e le cartelle del computer, crea una cartella, ne preleva file e cartelle e sceglie la cartella per i
file che invia. Browse funziona solo quando la voce **3** è attiva. Il programma legge e scrive con i diritti dell'utente alla
console. Da una console o da uno script, `--allow browse` fa lo stesso.

**Change (m).** Questa voce è disattivata all'inizio. Quando è attiva, un visualizzatore che controlla il computer può anche rinominare, spostare, copiare ed
eliminare i file e le cartelle che vede nel pannello dei file. Change funziona solo quando **Browse** è attivo, e il menu lo segnala quando
non lo è. L'eliminazione mette l'elemento nel cestino dell'utente alla console e non lo elimina mai in modo definitivo. Da una console o da uno
script, `--allow browse,modify` fa lo stesso.

<a id="file-activity"></a>
**File activity (f).** Il programma stampa una riga per ogni evento sui file, in inglese in ogni lingua: l'ora (ore, minuti,
secondi), il visualizzatore, il percorso completo, la dimensione e il risultato. Gli eventi sono: una cartella elencata, un file
ricevuto, un file inviato, una cartella creata, un elemento rinominato,
spostato, copiato o eliminato, un incolla di file e ogni rifiuto. Quando un visualizzatore se ne va, o smette di controllare il computer, il
programma stampa il riepilogo della sua attività sui file: quante cartelle, file e byte, e quanti rifiuti. Il programma conserva le ultime
5000 righe. Premere **f** in questo menu, oppure **F** mentre il programma è in esecuzione, per stamparle di nuovo. Un nome scelto da un visualizzatore viene mostrato
ripulito: un carattere di controllo, un carattere che inverte il verso del testo e un'interruzione di riga compaiono come carattere sostitutivo, quindi un
nome non può creare una riga falsa. Il programma scrive queste righe solo nella sua finestra. Il servizio di Windows non ha una finestra, quindi le
righe vanno perse, e il programma non ne conserva alcun file. Con il servizio, il registro del servizio contiene le altre notizie.

<a id="start-with-windows"></a>
**Start with Windows (8), solo Windows.** Il programma diventa un servizio di Windows. Allora:

- Si avvia con Windows, prima che qualcuno acceda, e si riavvia da solo se si ferma.
- Si vedono e si controllano la schermata di accesso e le richieste di Windows (UAC). Funziona anche **Ctrl+Alt+Del** nel menu ⋯.
- Usa il token che il programma conserva, quindi il codice resta lo stesso da un avvio al successivo.
- Si può riavviare il computer remoto dalla pagina e riconnettersi quando è di nuovo disponibile, senza nessuno sul posto.

Per attivarlo:

1. **L'utente remoto** sceglie prima il metodo (**1**, **2**, **3** o **4**) e avvia il programma una volta. Il servizio lo avvia
   con quel metodo.
2. **L'utente remoto** preme **5**, poi **8**, e conferma nella richiesta di Windows.
3. **Il programma** si copia in `C:\Program Files\AdHoc RemoteDesk` e crea lì il servizio. Mostra il codice e
   lo mette negli appunti.
4. **L'utente remoto** invia il codice una sola volta. Resta lo stesso dopo un riavvio.

Per disattivarlo, premere di nuovo **5**, poi **8**. Il servizio scrive ciò che fa in `adhoc-remotedesk-service.log`, in
`C:\Program Files\AdHoc RemoteDesk`.

✅ Il codice resta lo stesso dopo un riavvio con il metodo ③ con una [porta fissa](#way-3), con il metodo ①, e con il metodo ② quando l'indirizzo non
cambia.

❌ Il metodo ④ con due codici richiede che qualcuno al computer remoto incolli il codice della pagina, quindi non funziona senza nessuno sul posto.

<a id="new-token"></a>
**New token (9).** Il programma crea il suo token al primo avvio e lo conserva, quindi il token nel codice non cambia. Premere
**9** quando i codici dati prima non devono più far entrare nessuno. Il programma crea un nuovo token e mostra il nuovo codice al suo
avvio successivo. Se è il servizio a eseguire il programma, disattivare e riattivare il servizio con **8**.

<a id="how-to-connect"></a>

## Come connettersi

Ci sono quattro metodi per connettersi. Quello giusto dipende da dove si trovano il computer remoto e il proprio dispositivo. Trovare il
proprio caso in questa tabella:

| Metodo | Quando usarlo | Cosa configurare | Il codice da incollare nella pagina |
|:--|:--|:--|:--|
| [1️⃣ Stessa rete](#way-1) | Entrambi i dispositivi sono nella stessa casa, nello stesso ufficio, o sullo stesso Wi-Fi | Niente | `192.168.1.20:8765/K7QM2XHP9RTA4WZD8CNE-24NDRCK9` |
| [2️⃣ Da Internet](#way-2) | Il computer remoto ha un indirizzo pubblico, oppure il suo router inoltra una porta verso di esso | Una porta inoltrata | `203.0.113.7:8765/K7QM2XHP9RTA4WZD8CNE-24NDRCK9` |
| [3️⃣ Tramite AdHoc Relay](#way-3) | Entrambi i dispositivi sono dietro NAT e nessuno può inoltrare una porta | Un relay, una volta | `router.example.org:41933/K7QM2XHP9RTA4WZD8CNE-24NDRCK9` |
| [4️⃣ Diretta](#way-4) | Entrambi i dispositivi sono dietro NAT e non si ha un relay | Niente | `203.0.113.7:8765/K7QM2XHP9RTA4WZD8CNE-24NDRCK9` quando il router del computer remoto apre una porta.<br>Altrimenti `rd1a.…`, la risposta del programma al codice della pagina |

Con i metodi ①-③, e con il metodo ④ con un solo codice, il proprio dispositivo chiama il computer remoto. Con il metodo ④ con due codici, la pagina e il
programma si cercano a vicenda.

Ogni metodo richiede il token. Con i metodi ①-③, e con il metodo ④ con un solo codice, il token è nel codice, dopo `/`. Incollare l'intero codice
nella pagina, esattamente come l'ha stampato il programma. Con il metodo ④ con due codici, il token è contenuto nella risposta del programma.

L'app del telefono offre gli stessi quattro metodi, come riquadri. I passaggi sono gli stessi, ma sul telefono l'utente remoto tocca
**Show this screen** invece di avviare il programma. L'app mette il codice negli appunti del telefono, e anche **Share** lo invia.

✅ Si può voler connettersi più tardi, ore o giorni dopo aver ricevuto il codice. Allora il computer remoto deve restare acceso, con il programma
in esecuzione. Finché il programma è in esecuzione, impedisce da solo al computer di andare in stop. Lo schermo può spegnersi, e questo non ferma
il programma. Uno stop richiesto a mano, o un coperchio chiuso, mette comunque il computer in stop, e un computer in stop non lascia entrare nessuno:
[Wake-on-LAN](#your-computers) può riattivarlo.

<a id="way-1"></a>

### 1️⃣ Stessa rete

Usare questo metodo quando il proprio dispositivo e il computer remoto sono nella stessa rete: la stessa casa, lo stesso ufficio o lo stesso Wi-Fi.

1. **L'utente remoto** avvia `adhoc-remotedesk` e preme **1**. Il programma stampa il codice per questa rete e lo mette negli
   appunti, ad esempio `192.168.1.20:8765/K7QM2XHP9RTA4WZD8CNE-24NDRCK9`.
2. **L'utente remoto** invia il codice. Il token è al suo interno.
3. **Chi si connette** preme **1** nella pagina e incolla il codice nel campo sulla freccia. La pagina si connette.

Se il computer remoto è in più reti (un cavo e il Wi-Fi, oppure una VPN), il programma stampa il suo indirizzo in una
di esse. Per trovare il suo indirizzo in un'altra rete:

- **Windows**: eseguire `ipconfig` in un terminale e trovare la riga `IPv4 Address`, ad esempio `192.168.1.20`.
- **Linux**: eseguire `ip -4 addr` e trovare la riga `inet` del Wi-Fi o del cavo.
- **macOS**: aprire Impostazioni di Sistema > Rete > la connessione in uso > Dettagli.

Se il proprio dispositivo è in quell'altra rete, l'utente remoto mette quell'indirizzo nel codice, al posto di quello stampato.

✅ Quando Windows chiede se `adhoc-remotedesk` può ricevere connessioni, l'utente remoto lo consente per le reti private.

❌ Un Wi-Fi per gli ospiti spesso tiene separati i suoi dispositivi: usare il Wi-Fi principale.

<a id="way-2"></a>

### 2️⃣ Da Internet

Usare questo metodo quando il computer remoto è raggiungibile a un indirizzo pubblico. Può essere l'indirizzo del computer stesso, come ha
un server in affitto. Oppure può essere l'indirizzo del suo router, che passa la porta 8765 al computer.

1. **Sul router del computer remoto**, aprire la sua pagina web (di solito `http://192.168.1.1`). Inoltrare la porta TCP `8765` all'indirizzo
   del computer remoto, ad esempio `192.168.1.20`. Il menu si chiama Port Forwarding, Virtual Servers o NAT.
2. **Trovare l'indirizzo pubblico.** Il router lo mostra nella sua pagina di stato. Oppure aprire un qualsiasi sito "what is my IP" sul computer remoto.
3. **L'utente remoto** avvia `adhoc-remotedesk`, preme **2** e consente il programma nel firewall, anche per le reti pubbliche.
4. **Il programma** chiede l'indirizzo pubblico a un server STUN. Poi stampa il codice con quell'indirizzo e lo mette negli
   appunti.
   Se non arriva alcuna risposta, il programma stampa il codice con `<public address>` al suo interno. L'utente remoto vi mette al posto di questo
   l'indirizzo del passaggio 2: `203.0.113.7:8765/K7QM2XHP9RTA4WZD8CNE-24NDRCK9`.
5. **L'utente remoto** invia il codice.
6. **Chi si connette** preme **2** nella pagina e incolla il codice nel campo sulla freccia. La pagina si connette.

✅ Un server con un indirizzo pubblico non ha bisogno di un router. Basta che la porta 8765 sia aperta nel suo firewall.

Se il router del computer remoto non lascia entrare la pagina, la pagina segnala il computer remoto come non raggiunto. Chiede
`non raggiungibile: la porta è inoltrata sul suo router e il suo indirizzo è pubblico?`

![Metodo 2: il router del computer remoto non lascia entrare la pagina, e la pagina dice che cosa controllare](../page-2-broken.svg)

❌ A volte il provider non dà al router un indirizzo pubblico proprio (CGNAT). Allora l'indirizzo nella pagina del router è diverso
dall'indirizzo che mostra "what is my IP", e l'inoltro non può funzionare. Usare il metodo ③.

<a id="way-3"></a>

### 3️⃣ Tramite AdHoc Relay

Usare questo metodo quando sia il computer remoto sia il proprio dispositivo sono dietro NAT e nessuno può inoltrare una porta. Nessuno dei due dispositivi ha bisogno di
un indirizzo pubblico o di una porta inoltrata. Entrambi devono solo raggiungere un relay: un router OpenWrt o un server Linux con
[AdHoc Relay installato](https://github.com/AdHoc-Protocol/AdHocRelay#install). Il relay mette in contatto i due dispositivi.

**Cosa serve: un codice del relay.** Il proprietario del relay dà all'utente remoto un codice con tutto ciò che serve al programma:

- la password del relay, oppure una chiave,
- l'indirizzo del relay,
- la porta delle richieste del relay.

Ad esempio, `Tr7kQ2xZp4Lm9sWd👉router.example.org:40000👉`. Sul router, la pagina di AdHoc Relay copia il codice: **Ports**, poi
**Copy**. Su un computer Linux, `sudo adhoc-relay lines` lo stampa.

Il programma accetta qualsiasi [codice di AdHoc Relay](https://github.com/AdHoc-Protocol/AdHocRelay#the-lines). La prima forma è
**① Una porta assegnata a ogni avvio**, per un relay il cui indirizzo non cambia:

```text
Tr7kQ2xZp4Lm9sWd👉router.example.org:40000👉
```

Con questo codice, il programma associa una porta con la password a ogni avvio. Di conseguenza il codice che invia, cioè
`router.example.org:41933/…`, è diverso a ogni avvio.

**Una porta dinamica o una porta fissa.** Il relay dà al programma la sua porta di incontro in uno di due modi:

- **Una porta dinamica**: il codice del relay contiene la password del relay. Il programma ottiene una nuova porta a ogni avvio, quindi l'utente remoto
  deve inviare ogni volta un nuovo codice.
- **Una porta fissa**: il codice del relay contiene la chiave di una [porta fissa](https://github.com/AdHoc-Protocol/AdHocRelay#fixed-ports), che
  viene data dal proprietario del relay. Il programma ottiene la stessa porta a ogni avvio, quindi il codice resta lo stesso. Ci si connette a quella porta
  sempre di nuovo, e si raggiunge sempre lo stesso computer.

✅ Usare una porta fissa con il programma [avviato da Windows come servizio](#start-with-windows). Allora si può riavviare il computer
remoto e riconnettersi senza nessuno sul posto. Dopo il riavvio, il servizio avvia il programma e il codice è lo stesso.

<details>
<summary>Altre forme del codice del relay, e le sue regole</summary>

**② Una [porta fissa](https://github.com/AdHoc-Protocol/AdHocRelay#fixed-ports)**, la stessa forma con la chiave di quella porta:

```text
Fx2pL8wNq7Rk3mZa👉router.example.org:40000👉
```

Il programma si associa con la chiave alla porta delle richieste, e il relay risponde con la porta di quella chiave. Di conseguenza, il codice
che il programma invia, `router.example.org:41000/…`, ha lo stesso indirizzo e la stessa porta a ogni avvio. La chiave di un
[utente](https://github.com/AdHoc-Protocol/AdHocRelay#users) va nello stesso posto, al posto della password.

**③ L'indirizzo del relay [cambia](https://github.com/AdHoc-Protocol/AdHocRelay#a-relay-whose-address-changes)**:

```text
Tr7kQ2xZp4Lm9sWd🌐Rk8mP2qLx3Vb7NtY👉198.51.100.9:40000🌐40000👉
```

Qui 🌐 viene dopo la password al posto di 👉. Dice al programma di leggere l'indirizzo del relay:

- Tra i segni 🌐: una chiave di lettura, 👉, e il relay che conserva l'indirizzo, con la sua porta. Vi si può anche incollare il codice
  che il relay di un indirizzo fisso ha dato per questo relay, così com'è: `✏️Wk3vB9xQm5Tz2Lpe👀Rk8mP2qLx3Vb7NtY👉198.51.100.9:40000`.
  Il programma conserva la chiave di lettura e il relay, e tralascia la chiave di scrittura.
- Dopo l'ultimo 🌐: la porta delle richieste del relay, 40000.

💡 Quando si indica il relay solo con il suo indirizzo, il programma mostra questa forma una volta, sotto il codice che invia, con la
porta delle richieste compilata.

Il programma legge l'indirizzo a 198.51.100.9, porta 40000. Legge di nuovo l'indirizzo ogni 30 secondi e lo segue. Quando il
codice indica più relay che conservano l'indirizzo, ciascuno tra i propri segni 🌐, il programma li interroga a turno.

Il codice che il programma invia non cambia quando cambia l'indirizzo:

```text
🌐Rk8mP2qLx3Vb7NtY👉198.51.100.9:40000🌐41933👉/K7QM2XHP9RTA4WZD8CNE-24NDRCK9
```

A ogni connessione, la pagina legge l'indirizzo a 198.51.100.9 tramite HTTP, e poi si connette a esso alla porta 41933. Per questo,
il relay che conserva l'indirizzo deve rispondere tramite HTTP: su quel relay, **Settings > Ports > Reads over HTTP**
([A read from a browser](https://github.com/AdHoc-Protocol/AdHocRelay#a-read-from-a-browser)). È disattivato per impostazione predefinita. Il
programma fa una lettura tramite HTTP prima di mostrare il codice. Quando nessun relay risponde, il codice è `<its address now>:41933/…`, e un
nuovo codice arriva quando l'indirizzo cambia. Il programma dice come mantenere un solo codice.

Con la chiave di una porta fissa al posto della password, la porta nel codice è 41000, a ogni avvio.

✗ Una pagina che arriva tramite HTTPS non può leggere tramite HTTP. Per una pagina così, il programma mostra un secondo codice, con l'indirizzo attuale.

**Le regole del codice.** Il codice del relay ha una sola forma per ogni programma che lo accetta: questo programma, gli script del server
di AdHoc Relay e qualsiasi altro programma. Ogni programma legge il codice allo stesso modo:

- Una password o una chiave è di 16 lettere e cifre.
- Il relay è un nome o un indirizzo IPv4.
- Una porta è 1…65535, senza zeri davanti. Quando il codice non indica una porta, la porta è 40000.
- Si può tralasciare il 👉 finale.
- Si possono digitare 👉 e 🌐 come `>` e `@`, come sono scritti i casi di `lines.tsv`. Il programma conserva e mostra gli emoji.

Tutti i casi sono in [`docs/lines.tsv` di AdHoc Relay](https://github.com/AdHoc-Protocol/AdHocRelay/blob/main/docs/lines.tsv).
`host/src/lines.tsv` è una copia di quel file, e il programma legge ogni caso come dice il file. L'incontro stesso viene dal
runtime di AdHoc con cui è generato il protocollo (`host/protocol/lib/network/TCP/relay.rs`). Per le stesse chiavi, il programma
invia al relay gli stessi byte che mostra [`docs/vectors.tsv`](https://github.com/AdHoc-Protocol/AdHocRelay/blob/main/docs/vectors.tsv).

</details>

**I passaggi:**

1. **L'utente remoto** avvia `adhoc-remotedesk` e preme **3**.
2. Il programma chiede a che cosa conduce il relay. **L'utente remoto** preme **1**, AdHoc RemoteDesk. Per **2** (Desktop remoto di Windows)
   e **3** (un'altra porta), vedere [Il relay per altri server](#relay).
3. La prima volta, il programma chiede il relay. **L'utente remoto** incolla il codice del relay, come l'ha dato il suo proprietario.
4. **Il programma** mostra un codice per chi si connette, lo mette negli appunti e subito attende.
5. **L'utente remoto** invia il codice, con il token al suo interno, in chat o per posta.
6. **Chi si connette** preme **3** nella pagina e incolla l'intero codice, così come è arrivato, nel campo sulla freccia. La pagina si connette.

Al passaggio 3, dopo che l'utente remoto ha incollato il codice del relay, il programma non chiede altro. Il programma ricorda il codice, quindi la volta
successiva basta **Invio**. Al passaggio 4, il programma mostra questo:

```text
 📨 Send this line to whoever connects:
    ╭──────────────────────────────────────────────────────────╮
    │  router.example.org:41933/K7QM2XHP9RTA4WZD8CNE-24NDRCK9  │
    ╰──────────────────────────────────────────────────────────╯
 📋 It is in your clipboard already: just paste it into a message.

 👀 Waiting for whoever connects…
```

Mentre la pagina si connette, disegna il percorso della connessione: su fino al relay attraverso Internet, e di nuovo giù fino al
computer remoto:

![Metodo 3 nella pagina: il codice sale al relay attraverso Internet e scende di nuovo al computer remoto](../page-3-connecting.svg)

**Dove vanno i dati.** Prima, la pagina e il programma si incontrano al relay. I dati passano per il relay nel suo kernel, come con una porta
inoltrata. Poi la pagina e il programma provano a incontrarsi direttamente, oltre il relay. Lo fanno come con il [metodo ④](#way-4), ma
si inviano i loro due codici nella sessione cifrata, quindi nessuno invia codici a mano:

- Quando si incontrano, la sessione passa al metodo diretto, e il relay non trasporta più nulla.
- Quando non riescono a incontrarsi, ad esempio dietro due NAT simmetrici, la sessione resta sul relay.
- Quando sono in corso 2 incontri di questa pagina, o 8 incontri di tutte le pagine, il programma non ne avvia un altro, e la sessione
  resta sul relay.
- Quando il percorso diretto si interrompe, la pagina si connette di nuovo tramite il relay e riprova il percorso diretto.
- Mentre la sessione è sul percorso diretto, il puntatore e il suono possono andare come datagrammi: vedere [Il canale dei
  datagrammi](#way-4-datagrams).

La barra della pagina mostra il percorso attuale: **Diretta** o **Tramite relay**.

✅ L'utente remoto invia il codice in un messaggio privato, perché chiunque abbia il codice può provare il token che contiene.

**Altri modi per indicare il relay.** L'utente remoto può anche digitare solo l'indirizzo del relay. Allora il programma chiede la
password o la chiave (16 caratteri). Da una console o da uno script, usare questo comando:

```text
adhoc-remotedesk --relay 'Tr7kQ2xZp4Lm9sWd👉router.example.org:40000👉'
```

Mettere il codice del relay tra virgolette. Senza virgolette, un `>` digitato al posto di 👉 è una redirezione della shell. Usare virgolette singole in PowerShell e nelle
shell di Linux e macOS, e virgolette doppie in `cmd`.

Sul telefono, incollare il codice del relay nel campo del relay. L'app sposta la password o la chiave nel suo campo.

**Per quanto tempo funziona il codice.** Il codice funziona finché il programma è in esecuzione: giorni o settimane, anche senza nessuno al computer remoto.
Dopo il suo avvio, il programma non ha bisogno di altro, e nessuno deve premere nulla sul posto.

Mentre il programma attende, tiene una porta al relay (la associa) e la mantiene aperta con dei colpetti (piccoli pacchetti).
Dopo ogni incontro, il programma bussa di nuovo subito e attende alla stessa porta. Se la connessione si interrompe, la pagina chiama di nuovo lo
stesso codice e incontra lì il computer remoto. Anche un secondo visualizzatore usa lo stesso codice.

Queste cose pongono fine al codice, oppure ne danno uno nuovo:

- **Il programma si ferma, oppure il computer remoto va in stop.** Il relay conserva la porta per un minuto dopo l'ultimo colpetto (l'impostazione di AdHoc
  Relay Hold, `wait`). Poi dà la porta ad altri. Il programma impedisce da solo al computer di andare in stop, ma uno
  stop richiesto a mano, o un coperchio chiuso, lo mette comunque in stop.
- **Il relay si riavvia, oppure la sua password cambia.** Il programma si associa di nuovo da solo, con lo stesso id (8 byte casuali che
  sceglie al suo avvio). Se nel frattempo il relay non ha dato la porta a nessun altro, il codice resta. Se l'ha data, il programma stampa
  un nuovo codice.
- **Il programma si avvia di nuovo.** Un nuovo avvio ottiene una nuova porta, e quindi un nuovo codice. Ma quando il programma si avvia di nuovo come
  amministratore, si associa con lo stesso id e conserva la porta e il codice. Con una porta fissa, il codice resta anche a un nuovo avvio.

Quando il programma stampa un nuovo codice, lo mette anche negli appunti. L'utente remoto invia di nuovo il nuovo codice.

<details>
<summary>Quando il programma si associa di nuovo da solo</summary>

Queste modifiche non pongono fine al codice, perché il programma si associa di nuovo con lo stesso id:

- **L'indirizzo del relay cambia**, e il codice del relay legge l'indirizzo. Il programma legge di nuovo l'indirizzo ogni 30 secondi,
  si associa al nuovo indirizzo con lo stesso id e vi ottiene la stessa porta. Il codice con 🌐 resta lo stesso: la pagina legge il
  nuovo indirizzo da sola. Un codice con l'indirizzo al suo interno cambia: il programma stampa il nuovo codice e lo mette di nuovo negli appunti,
  e l'utente remoto lo invia di nuovo.
- **L'indirizzo del computer remoto cambia.** Il relay rifiuta un colpetto da un indirizzo da cui la porta non era stata associata. Allora il
  programma si associa di nuovo subito, con lo stesso id, e ottiene la stessa porta.
- **Un'associazione periodica.** Il programma si associa di nuovo con la frequenza che dice il relay (ogni 30 minuti per impostazione predefinita). Si associa di nuovo anche quando
  la porta lo rifiuta tre volte di seguito.

</details>

<details>
<summary>Come funziona l'incontro, passo per passo</summary>

| Passo | Chi | Che cosa accade |
|:--|:--|:--|
| | L'utente remoto | Avvia `adhoc-remotedesk` e preme **3**. La prima volta, incolla il codice del relay: il relay, la sua password e l'indirizzo in un solo codice |
| ① | Il programma | Si associa a una porta alla porta delle richieste del relay. Invia l'id della sua chiave, il proprio id (8 byte casuali di questo avvio) e 8 byte di HMAC. La chiave calcola l'HMAC dei due id e dell'indirizzo da cui il relay vede il programma.<br>La chiave stessa non viene mai inviata.<br>Il relay risponde con una porta che nessun altro tiene (`41933` nel codice), data a quell'id. Oppure risponde con la porta fissa della chiave.<br>La risposta dice anche ogni quanto bussare, quanto dura un tentativo di chiamata e ogni quanto associarsi di nuovo. La chiave firma la risposta, e il programma non accetta una risposta senza quella firma |
| ② | Il programma | Stampa il codice e lo mette negli appunti |
| ③ | Il programma | Bussa alla porta ogni 20 secondi, anche mentre chiama. Un colpetto è di 16 byte di HMAC dell'id, della porta e dell'indirizzo, ricalcolato a ogni associazione.<br>Da allora in poi, il programma chiama la porta: un tentativo di fino a 31 secondi dopo l'altro.<br>Chiama e bussa da una sola porta di origine, ai tempi che il relay ha dato. Poiché il programma chiama verso l'esterno, il suo stesso NAT lascia entrare la risposta.<br>Solo l'indirizzo che ha bussato può attendere alla porta (da quella porta di origine, quando il suo NAT la mantiene). Un estraneo che trova la porta, o un visualizzatore dietro lo stesso NAT, non prende mai il posto del programma |
| ④ | L'utente remoto | Invia il codice, con il token al suo interno, in chat o per posta |
| ⑤ | Chi si connette | Preme **3** nella pagina e incolla l'intero codice, così come è arrivato, nel campo sulla freccia. La pagina si connette |
| ⑥ | Il relay | Unisce i due tentativi in una sola connessione, nel suo kernel. Da allora in poi passa i dati come una porta inoltrata |
| ⑦ | La pagina e il programma | Controllano la chiave e il token, poi mostrano lo schermo: vedere [Quando ci si connette](#when-you-connect). Il relay non legge nulla, perché i dati sono cifrati tra la pagina e il programma |
| ⑧ | La pagina e il programma | Si inviano a vicenda i loro codici di WebRTC nella sessione e provano a incontrarsi direttamente. Quando si incontrano, la pagina accede di nuovo sul percorso diretto e lascia il relay. Quando non si incontrano, la sessione resta sul relay |

Il [README di AdHoc Relay](https://github.com/AdHoc-Protocol/AdHocRelay#how-it-works) mostra come il relay fa passare la connessione
attraverso entrambi i NAT.

</details>

<details>
<summary>Perché AdHoc Relay e non un server TURN o una VPN</summary>

| | Un server TURN o una VPN | AdHoc Relay |
|:--|:--|:--|
| Porte inoltrate nelle case | Nessuna | Nessuna |
| Il video lungo il suo percorso | Un programma nel mezzo lo riceve e lo invia di nuovo | Il kernel del relay lo fa passare, come una porta inoltrata. Nessun programma sta in mezzo |
| Carico sul punto di mezzo | Alto: ogni byte | Come per una porta inoltrata: un record per connessione, e nulla viene copiato. Un router debole regge molte connessioni |
| Di che cosa ha bisogno il punto di mezzo | Un server dimensionato per il traffico | Un piccolo server Linux, oppure il router OpenWrt di una casa con un indirizzo pubblico |
| Velocità | Il programma del relay può essere la parte più lenta | Conta solo la rete verso il relay e da esso. Niente attende un programma |

</details>

<a id="relay"></a>

#### Il relay per altri server

Il relay può condurre anche a un altro server sul computer remoto o nella sua rete, invece che ad AdHoc RemoteDesk. Ad esempio,
può condurre a Desktop remoto di Windows, a SSH o a un server VNC. Ci si connette con il programma proprio di quel server, non con la pagina.
Sul computer remoto, `adhoc-remotedesk` si limita a collegare chi arriva tramite il relay a quel server e a passare i byte
senza modificarli. La pagina, il token e la chiave di AdHoc RemoteDesk non partecipano: è quel server stesso a verificare chi arriva.

Dopo che l'utente remoto preme **3**, il programma chiede a che cosa conduce il relay:

```text
 🤝 Use AdHoc Relay as the way to:
    1  🖥️  AdHoc RemoteDesk           the page of AdHoc RemoteDesk, as on the other ways
    2  🪟  Windows Remote Desktop     Remote Desktop Connection ( mstsc ): a long, strong password on the account is a must
    3  🔌  Another port               of this computer or of its network: you type which
```

| Tasto | Conduce a | Ci si connette con |
|:--|:--|:--|
| **1** | AdHoc RemoteDesk | La pagina, come sopra |
| **2** | Desktop remoto di Windows, alla porta 3389 del computer remoto | **Remote Desktop Connection** (`mstsc`) sul proprio computer.<br>Come **Computer**, digitare il codice che mostra il programma, `router.example.org:41933` |
| **3** | La porta che l'utente remoto digita:<br>`22` sul computer remoto, oppure `192.168.1.5:5900` nella sua rete | Il programma di quel server:<br>`ssh -p 41933 router.example.org`, oppure un visualizzatore VNC a `router.example.org:41933` |

Da una console o da uno script, aggiungere `--forward`:

```text
adhoc-remotedesk --relay 'Tr7kQ2xZp4Lm9sWd👉router.example.org:40000👉' --forward 3389
```

Allora il programma mostra il codice senza token, `router.example.org:41933`, e attende, come con il metodo ③. Dopo ogni connessione,
attende di nuovo alla stessa porta, per la connessione successiva o per la stessa dopo un'interruzione.

Il programma unisce al massimo 64 connessioni a quel server per volta. Chiude una connessione che arriva quando ce ne sono già 64
unite, e una connessione in cui nessun byte passa, in nessuna direzione, nei primi 60 secondi.

Con `adhoc-remotedesk`, i dati di questi server passano sempre per il relay. Gli script di AdHoc Relay si incontrano direttamente quando i
due possono: [AdHoc Relay Server](https://github.com/AdHoc-Protocol/AdHocRelay#any-port-of-the-server) sul computer remoto,
e [AdHoc Relay Client](https://github.com/AdHoc-Protocol/AdHocRelay#adhoc-relay-client) sul proprio, con lo stesso token.

✅ Per **2**, Desktop remoto deve essere attivo: Windows Pro o superiore, **Impostazioni > Sistema > Desktop remoto**. Windows Home non ha
Desktop remoto: usare **1**. Quando nulla risponde alla porta 3389, il programma lo dice al suo avvio.

✅ L'account con cui si accede deve avere una password, perché Desktop remoto non fa entrare account senza password. Sceglierla lunga: vedere
l'avviso qui sotto.

✅ Il computer remoto resta acceso e attivo finché ci si può connettere. Un computer in stop non lascia entrare nessuno.

> [!WARNING]
> Dare all'account di Windows una password lunga prima di usare **2**. La porta di incontro è aperta per tutto il tempo in cui il programma attende,
> e Remote Desktop Connection non può bussare. Quindi chiunque chiami quella porta raggiunge l'accesso di Windows, come con la porta 3389 inoltrata
> su un router. Aspettarsi tentativi di indovinare la password. Programmi su Internet provano ogni porta di ogni indirizzo. Quando una porta risponde come Remote
> Desktop, questi programmi provano nomi e password, migliaia, giorno e notte. La password è l'unica cosa che li ferma:
>
> - Usare per l'account una password lunga e solo sua: 16 caratteri o più, oppure quattro o cinque parole casuali. Non usarla altrove.
> - Non accedere con un account chiamato Administrator, admin o user. Questi nomi vengono provati per primi.
> - Tenere il codice riservato e arrestare il programma quando nessuno ne ha bisogno.

AdHoc Relay blocca anche un indirizzo con più di 5 connessioni brevi (password rifiutate) a quella porta
([Guard against guessing](https://github.com/AdHoc-Protocol/AdHocRelay#guard-against-guessing)). Ma la password resta la prima difesa.

<a id="way-4"></a>

### 4️⃣ Diretta

Usare questo metodo quando entrambi i computer sono dietro NAT e non si ha un relay. La pagina e il programma si connettono direttamente, senza nessuno
in mezzo. Non si installa nulla, non si inoltra alcuna porta e non si affitta nulla.

**Sul computer remoto**, avviare il programma e premere **4**. Da una console o da uno script, usare questo comando:

```text
adhoc-remotedesk --direct
```

Il numero di codici da scambiare dipende dal router del computer remoto:

| Il router del computer remoto | Codici | |
|:--|:--|:--|
| Apre una porta verso il programma quando il programma la richiede, e ha un indirizzo pubblico | Uno: `address:port/token`, come con il metodo ② | [Un codice](#way-4-one) |
| Non apre alcuna porta, oppure non ha un indirizzo pubblico proprio | Due: `rd1o.…` va all'utente remoto, `rd1a.…` torna indietro | [Due codici](#way-4-two) |

Il programma lo scopre da solo alcuni secondi dopo l'avvio, e dice di quale caso si tratta.

<a id="way-4-one"></a>

#### Un codice: il router apre una porta

Il programma chiede al suo router di inoltrare la porta 8765 al programma. È l'inoltro di porta del metodo ②, ma lo fa il programma,
non una persona. I router accettano queste richieste in tre protocolli, e il programma li parla tutti: UPnP (la maggior parte dei router
domestici lo parla), NAT-PMP e PCP. Negli stessi protocolli, il programma chiede anche UDP sullo stesso numero di porta.

Poi il programma controlla che l'indirizzo del router sia pubblico, senza un NAT del provider prima del router. Quando il router ha aperto la
porta e il suo indirizzo è pubblico, il programma mostra il codice del metodo ②:

```text
 📨 Send this line to whoever connects:
    ╭──────────────────────────────────────────────────╮
    │  203.0.113.7:8765/K7QM2XHP9RTA4WZD8CNE-24NDRCK9  │
    ╰──────────────────────────────────────────────────╯
 📋 It is in your clipboard already: just paste it into a message.

 🔁 If that line does not connect: paste here the line from the page ( rd1o.… ), then Enter
```

1. **L'utente remoto** invia questo codice. Il programma lo ha già messo negli appunti, con il token al suo interno.
2. **Chi si connette** preme **2** nella pagina, perché questo è un codice del metodo ②, e vi incolla il codice. La pagina si connette.

Da qui in poi, tutto è come con il metodo ②. Non usare **4** per questo codice: con **4**, il campo della risposta compare solo dopo che la pagina ha creato
il proprio codice.

Il router tiene la porta per un'ora, e finché il programma è in esecuzione, la richiede di nuovo ogni mezz'ora:

- Quando si chiude il programma (con **Ctrl+C** o con la sua finestra), il programma chiude la porta.
- Quando il programma si ferma senza chiudere la porta, il router la libera entro l'ora.
- Un router che mantiene le porte solo in modo permanente mantiene la porta finché il router non si riavvia.
- Quando il router dà un'altra porta dopo il riavvio, il programma stampa il nuovo codice.

✅ Quando Windows chiede se `adhoc-remotedesk` può ricevere connessioni, l'utente remoto lo consente, anche per le reti pubbliche.

✅ Un router che non risponde ha UPnP disattivato. La sua pagina web (di solito `http://192.168.1.1`) ha un interruttore per UPnP, spesso sotto
Avanzate o NAT. Oppure usare i due codici, che non hanno bisogno di UPnP.

❌ Dalla stessa rete, il codice per Internet può non connettersi, perché molti router non rimandano all'interno il proprio indirizzo.
Con il metodo ④ il programma non stampa alcun codice per questa rete, ma attende anche il metodo ①. Quindi, nella stessa rete, premere **1** nella
pagina. Poi incollare il codice per Internet con due modifiche: l'indirizzo del computer remoto in quella rete e la porta 8765. Lasciare la parte
dopo `/` così com'è, ad esempio `192.168.1.20:8765/K7QM2XHP9RTA4WZD8CNE-24NDRCK9`. Il [metodo ①](#way-1) mostra come trovare quell'indirizzo.

Quando il router non apre alcuna porta, oppure il suo indirizzo non è pubblico (prima di esso c'è un NAT del provider), usare i due codici.

<a id="way-4-two"></a>

#### Due codici: la pagina e il programma si incontrano tramite WebRTC

La pagina e il programma si incontrano tramite WebRTC, come fa una videochiamata in un browser. Il browser ha WebRTC integrato, e il programma ha
il proprio. Entrambi chiedono a server STUN pubblici e gratuiti l'indirizzo con cui Internet li vede. Un server STUN dice a un computer solo
questo indirizzo. Lo schermo e l'input vanno direttamente tra la pagina e il programma.

Chi si connette e l'utente remoto si scambiano a mano due brevi codici, tramite un qualsiasi servizio di messaggistica:

- Il codice della pagina `rd1o.…` va da chi si connette all'utente remoto.
- La risposta del programma `rd1a.…` torna a chi si connette, con il token al suo interno.

1. **L'utente remoto** avvia `adhoc-remotedesk` e preme **4**. Il programma interroga i suoi 11 server STUN e attende il codice
   della pagina. Quando il router non ha aperto alcuna porta, il programma mostra questo:

   ```text
    📥 Paste here the line from the page ( rd1o.… ), then Enter
    💡 On the page: 4, then Make the line - it goes into the clipboard there
   ```

2. **Chi si connette** preme **4** nella pagina, poi **Crea codice** sulla freccia ①. Il browser interroga i quattro server STUN della pagina per ottenere
   l'indirizzo del proprio dispositivo. Nell'immagine, ogni server riceve ✓, oppure diventa pallido con ✕.
3. **Chi si connette** invia il codice della pagina `rd1o.…` all'utente remoto, in chat o per posta. La pagina ha già messo il codice negli appunti. Se
   il browser non consente alla pagina di accedere agli appunti, premere **Metti negli appunti**.

   La pagina mostra allora quali server STUN hanno risposto, il proprio codice in viaggio verso l'utente remoto e l'attesa della risposta:

   ![Metodo 4 nella pagina: i server STUN hanno risposto, la pagina ha inviato il proprio codice e attende la risposta](../page-4-waiting.svg)

4. **L'utente remoto** incolla il codice della pagina nella finestra del programma e preme **Invio**. Il programma interroga i server STUN che
   hanno risposto all'avvio. Poi stampa la sua risposta `rd1a.…` con il token al suo interno e la mette negli appunti.

   Da quel momento, il programma invia ogni secondo un breve pacchetto agli indirizzi della pagina. Di conseguenza, il NAT del computer remoto
   si apre per questi indirizzi e lascia entrare la pagina.
5. **L'utente remoto** rinvia la risposta a chi si connette dagli appunti, in un messaggio privato. Farlo entro 15 minuti, perché
   il programma attende la pagina per questo tempo.
6. **Chi si connette** incolla la risposta sulla freccia ②, nella stessa pagina. La pagina si connette e attende un minuto l'incontro. Una pagina ricaricata
   dimentica a quale codice appartiene la risposta.
7. **La pagina e il programma** si incontrano. Poi la pagina controlla la chiave, invia il token e mostra lo schermo (vedere
   [Quando ci si connette](#when-you-connect)).

   Per incontrarsi, ICE prova gli indirizzi di entrambi i codici, coppia per coppia, e trova un percorso attraverso entrambi i NAT. DTLS cifra questo percorso, e
   si apre un canale dati.

La finestra del programma mostra la risposta, e poi l'incontro:

```text
 ✅ The answer is ready
 📨 Send this line to whoever connects:
    ╭───────────────────╮
    │  rd1a.ERBmeVBk…   │
    ╰───────────────────╯
 📋 It is in your clipboard already: just paste it into a message.

 🤝 Met the page: straight, through both routers
```

Nella pagina, la connessione è attiva. La pagina e il programma si sono incontrati direttamente, attraverso entrambi i router, e il computer remoto ha lasciato
entrare chi si connette:

![Metodo 4 nella pagina: la pagina e il programma si sono incontrati direttamente attraverso entrambi i router, e la connessione è attiva](../page-4-alive.svg)

Ogni coppia di codici serve una connessione. Un secondo visualizzatore, o lo stesso visualizzatore dopo un'interruzione della connessione, crea un nuovo codice nella
pagina e lo invia. Il programma legge i codici nella sua finestra mentre è in esecuzione, e ogni codice ha la propria risposta e il proprio incontro.

Una breve perdita della rete non termina la sessione, ad esempio il passaggio dal Wi-Fi ai dati mobili. Il programma attende la
pagina fino a 20 secondi, e la pagina attende il programma 15 secondi. Quando il programma sente di nuovo la pagina, dal suo nuovo
indirizzo, la sessione prosegue. Il canale di dati è impostato per i collegamenti lunghi: tiene più dati in transito prima che la
pagina li confermi.

I due codici funzionano anche in una sola rete, perché la risposta contiene l'indirizzo del computer remoto in quella rete. Ma il metodo ① è
più semplice lì. Con `--direct`, il programma attende per tutto il tempo anche a `--listen` per i metodi ① e ②. Stampa i loro codici quando
il suo router ha aperto una porta.

✅ L'utente remoto invia la risposta in un messaggio privato, perché la risposta contiene il token.

❌ Un telefono in una rete mobile non può incontrarsi direttamente con un router che lascia entrare solo ciò che ha richiesto. La rete del telefono dà al
telefono una nuova porta per ogni indirizzo. Il router scarta i pacchetti da una porta a cui non ha scritto.

❌ Nemmeno due NAT simmetrici possono incontrarsi direttamente.

La pagina e il programma conoscono entrambi i lati prima di provare a incontrarsi:

- La pagina comunica la sua rete quando crea il suo codice.
- Il programma comunica il suo router quando si avvia. Lo mostrano i server STUN che rispondono da un altro dei loro indirizzi.
- Dopo che si incolla la risposta, la pagina dice subito che la pagina e il programma non si incontreranno.

In questi casi, usare il metodo ③.

<details>
<summary>Che cosa contengono i due codici</summary>

| Codice | Creato da | Che cosa contiene | Lunghezza |
|:--|:--|:--|:--|
| `rd1o.…` | La pagina, quando si preme **Crea codice** | Gli indirizzi a cui i server STUN hanno visto il proprio dispositivo<br>Il nome e la password della pagina per questo incontro<br>L'impronta del certificato della pagina | Circa 110 caratteri |
| `rd1a.…` | Il programma, quando l'utente remoto incolla il codice della pagina | Lo stesso per il programma<br>L'indirizzo del programma nella sua rete, e il suo indirizzo IPv6 pubblico quando ne ha uno<br>Il token | Circa 160 caratteri |

Ogni indirizzo aggiunge circa 10 caratteri.

Il codice della pagina non contiene l'indirizzo del proprio dispositivo nella sua rete, perché il browser nasconde questo indirizzo. Ogni codice contiene
fino a pochi indirizzi. I server STUN possono vedere un computer a più indirizzi quando il suo traffico esce per più strade (ad
esempio, una VPN per alcuni siti). La pagina e il programma provano ogni indirizzo.

</details>

<details>
<summary>I server STUN</summary>

Non tutti i server STUN sono raggiungibili da ogni luogo. Google è bloccato nella Cina continentale, e un server in Cina può essere lento all'estero o
non disponibile. Per questo motivo, la pagina e il programma interrogano ciascuno più server e proseguono con quelli che rispondono:

| Dove | Il programma interroga | La pagina interroga |
|:--|:--|:--|
| In tutto il mondo | Google, Cloudflare, Twilio, Nextcloud, sipgate | Google, Cloudflare |
| Cina continentale | Xiaomi, Bilibili, Mango TV, Douyu, Tencent | Xiaomi |
| Hong Kong | Amazon (regione ap-east-1) | Amazon (regione ap-east-1) |

- Il programma interroga tutti i suoi 11 server all'avvio e conserva quelli che rispondono, i più vicini per primi. A ogni incontro,
  interroga di nuovo solo questi server. L'indirizzo con cui Internet vede il programma dipende dal socket, e ogni incontro ha il suo socket.
- La pagina interroga i suoi quattro server contemporaneamente ogni volta che si preme **Crea codice**, e li attende al massimo 4 secondi.
  La pagina ha meno server perché da cinque server in su un browser rallenta la ricerca.

</details>

<a id="way-4-datagrams"></a>

#### Il canale dei datagrammi: puntatore e suono

Quando la sessione usa il percorso diretto, la pagina e il programma aprono un secondo canale dati. Questo canale porta
datagrammi. Un datagramma è un singolo pacchetto che la rete non rinvia se va perso. Il canale usa la stessa connessione della
sessione, quindi non apre alcuna porta.

**Dove funziona**

- Funziona sul metodo ④, e sul metodo ③ dopo che la sessione passa al percorso diretto.
- Non funziona attraverso il relay, né sul metodo ① né sul metodo ②. Lì tutti i dati vanno sul flusso.
- Il browser della pagina deve supportare i canali dati WebRTC. La pagina e il programma devono essere della stessa versione.

**Che cosa porta.** Il canale porta solo dati che un valore successivo sostituisce:

- la posizione del proprio puntatore, dalla pagina al computer remoto,
- la posizione del puntatore del computer remoto, dal computer remoto alla pagina,
- il suono del computer remoto, dal computer remoto alla pagina,
- il proprio microfono, dalla pagina al computer remoto.

Tutto il resto resta sul flusso: i pulsanti e la rotellina del mouse, i tasti, il testo, l'input touch, il video, gli appunti e i
file. La qualità del video non cambia. Il registro dell'attività dei file non cambia.

**Come aiuta.** Su un collegamento che perde pacchetti, un pacchetto perso ritarda, sul flusso, tutti i dati che lo seguono. Sul
canale dei datagrammi, un pacchetto perso non ritarda nulla. Il puntatore e il suono restano aggiornati. Quando un pacchetto di
suono va perso, la pagina e il programma ricostruiscono il suono di quel pacchetto, quindi il suono non scatta. Su un collegamento
che non perde pacchetti, il canale non cambia quasi nulla.

**Sicurezza**

- Il canale è dentro la stessa connessione cifrata del flusso. Prima che il canale si apra, il percorso diretto controlla la
  chiave di ogni lato.
- Il programma accetta i datagrammi solo dal visualizzatore che ha effettuato l'accesso con il token.
- Il programma accetta il puntatore e il microfono solo dal visualizzatore che controlla il computer. `--deny input` e
  `--deny microphone` valgono per i datagrammi come per il flusso.
- Il programma limita il numero e la dimensione dei datagrammi di un visualizzatore. Scarta i datagrammi oltre il limite, e il
  flusso non ne risente.
- Il programma scarta un datagramma non valido, e la sessione continua.

**Quando il canale non è aperto.** La sessione funziona sempre sul flusso, e il canale è un'aggiunta. Quando il canale non è
aperto, si chiude, o l'altro lato non lo supporta, il puntatore e il suono vanno sul flusso. Non si vede alcun errore.

**Che cosa si vede.** La riga delle statistiche dello schermo, sulla pagina, termina con `puntatore e suono: datagrammi` o
`puntatore e suono: flusso`. La riga mostra questo solo quando la sessione usa il percorso diretto. La finestra del programma
mostra una riga quando il canale si apre e una riga quando si chiude:

```text
 📡 Il puntatore e il suono ora vanno come datagrammi, fuori dal flusso: un pacchetto perso non li trattiene più
 📡 Il canale dei datagrammi è chiuso ( 1200 inviati, 1196 ricevuti, 4 scartati ): il puntatore e il suono tornano sul flusso
```

**Impostazioni e costo.** Non serve alcuna impostazione, e il canale non richiede alcuna porta. Il canale si avvia da solo. Quando
il puntatore non si muove e non suona nulla, il canale non usa CPU né rete, e non ha alcun timer. Per il puntatore e il suono
insieme usa meno di 30 KB al secondo, e nulla della banda del flusso.

<a id="when-you-connect"></a>

## Quando ci si connette

Gli stessi passaggi avvengono con ogni metodo. L'immagine li mostra in ordine: la connessione diventa cifrata, il computer remoto dimostra
la sua chiave, la pagina invia il token e arriva lo schermo:

![Quando ci si connette: la connessione diventa cifrata, il computer remoto dimostra la sua chiave, la pagina invia il token e arriva lo schermo](../connect.svg)

Il codice contiene una verifica della chiave del computer remoto. La verifica è costituita dagli 8 caratteri dopo il token e `-`, e questi
caratteri sono i primi 40 bit dell'SHA-256 della chiave.

Nell'handshake, il computer remoto dimostra la sua chiave, e la pagina confronta questa chiave con la verifica prima di inviare il token.
Se a quell'indirizzo risponde un altro computer, la sua chiave non corrisponde e non riceve il token. La pagina dice allora
`Non è il computer del codice`, e l'immagine lo mostra sul computer remoto.

Non si confronta nulla a mano. Il codice è la prova, perché l'utente remoto lo ha inviato a chi si connette.

Se si digita a mano un codice senza la verifica, la pagina conserva la chiave che ha visto per prima a quell'indirizzo. In seguito, la pagina rifiuta
un'altra chiave a quell'indirizzo. Se il computer remoto ha ricevuto una nuova chiave di proposito (un nuovo `host.key`), premere
**Dimentica la chiave di questo computer** una volta. Un codice con la verifica non richiede questo passaggio, perché il codice indica la nuova chiave.

<a id="your-computers"></a>

## I propri computer

La pagina conserva i computer a cui ci si è connessi, ciascuno con un nome che si assegna, ad esempio **Portatile di mamma** o **Ufficio**.
L'elenco è in cima alla pagina, sopra i quattro metodi. Premere un nome per connettersi: la pagina usa il metodo e il codice propri di quel computer.

| Che cosa | Come |
|:--|:--|
| Aggiungere un computer | Premere **📷 Scansiona** sul campo del codice e puntare il telefono sul codice QR nella finestra del programma.<br>La pagina chiede **Quale computer è?**. Digitare un nuovo nome, oppure premere un nome già presente.<br>Quando il codice ha un indirizzo che è già nell'elenco, la pagina propone il nome di quell'indirizzo |
| Dargli il suo nuovo codice | Il codice cambia dopo un [nuovo token](#new-token), e a ogni avvio con il metodo ③ con una porta dinamica.<br>Premere **📷 Aggiorna** sul computer e leggere di nuovo il codice QR: lo stesso nome riceve il nuovo codice.<br>Oppure scansionare con **📷 Scansiona** e premere il nome del computer |
| Vedere il suo codice | **Codice** mostra il codice sotto il nome, e lo nasconde di nuovo |
| Portarlo sul proprio computer | Premere **Copia**, oppure **Invia** su un telefono (a un'app di messaggistica o alla posta).<br>Sul proprio computer, incollare il codice nella pagina lì |
| Riattivarlo | **⏰ Riattiva**: un altro computer della sua rete, connesso e controllato ora da questa pagina, gli invia il segnale di Wake-on-LAN.<br>Il pulsante compare per un computer che ha comunicato la sua scheda di rete quando ci si è connessi |
| Dargli un altro nome | ✎ |
| Dimenticarlo | ✕ |

✅ Per riattivare un computer, attivare Wake-on-LAN per la sua scheda di rete in due posti. Uno è il suo BIOS o UEFI. L'altro è il
driver della scheda in Windows: **Risparmio energia**, **Consenti al dispositivo di riattivare il computer**. Un computer collegato con un cavo si riattiva in modo più
sicuro di uno sul Wi-Fi.

La pagina conserva anche un codice incollato a mano, dopo che il computer remoto ha lasciato entrare. La pagina lo conserva con il nome che
il computer remoto comunica, e ✎ gli dà il nome scelto. La risposta `rd1a.…` del metodo ④ vale per un solo incontro. Quando si scansiona la risposta,
va nel suo campo e si connette, ma la pagina non la conserva.

La pagina conserva 20 computer, l'ultimo usato per primo, nel browser in cui si apre la pagina. Un altro browser o un altro dispositivo ha
il proprio elenco.

**📷 Scansiona** mostra la fotocamera nella pagina quando il browser lo consente:

- Una pagina aperta dai Download di un telefono non ottiene la fotocamera. Allora **📷 Scansiona** apre l'app della fotocamera del telefono. Si scatta una foto del
  codice, e la pagina legge il codice nella foto.
- Su un computer senza fotocamera, **📷 Scansiona** chiede un'immagine, ad esempio una schermata della finestra del programma.

Il lettore di codici integrato del browser legge il codice quando il browser ne ha uno (Chrome su Android). In caso contrario, la pagina legge il codice da sola.

### La lingua della pagina

La pagina parla dieci lingue: inglese (English), cinese semplificato (简体中文), cinese tradizionale (繁體中文), giapponese (日本語), coreano (한국어),
tedesco (Deutsch), francese (Français), spagnolo (Español), portoghese (Português) e italiano (Italiano). Adotta la lingua del
browser. Quando la lingua del browser non è una di queste, la pagina parla inglese. Le stesse dieci lingue sono usate per questa
guida: vedere
l'elenco delle lingue in cima.

Per cambiare lingua, usare l'elenco in alto a destra nella pagina. In una sessione, premere ⋯ nella barra: l'elenco è
in fondo al menu ⋯. La pagina conserva la scelta nel browser. La pagina iniziale cambia subito. Un computer già aperto
cambia lingua quando ci si connette di nuovo.

La pagina non traduce ciò che arriva dal computer remoto: i nomi di file e cartelle, il nome del computer e i
messaggi del browser. L'immagine della console del programma nel diagramma resta in inglese.

### La lingua del programma

Il programma e l'app Android parlano le stesse dieci lingue della pagina. Il programma adotta la lingua del sistema. L'app adotta
la lingua del telefono, oppure la lingua che si sceglie per l'app nelle impostazioni di Android. Quando la lingua del sistema non
è una delle dieci, il programma parla inglese.

Per cambiare la lingua del programma, premere **6** alla prima domanda e scegliere una lingua dall'elenco. Il programma conserva la
scelta in `adhoc-remotedesk.settings`. Da una console o da uno script, usare `--lang <code>` (vedere [Opzioni del programma](#program-options)).
Le righe dell'[attività sui file](#file-activity) restano in inglese in ogni lingua, perché altri programmi possono leggerle.

<a id="in-a-session"></a>

## In una sessione

Durante una sessione, la barra della pagina sta sopra la parte alta dello schermo del computer remoto. Per nascondere la barra e avere l'intero schermo,
tirare la barra in alto per la sua maniglia, oppure premere la maniglia. La maniglia è la breve linguetta con tre linee sotto la barra. Tirare o premere
di nuovo la maniglia per riportare la barra. La pagina ricorda dove è stata lasciata la barra.

A sinistra della barra si vede:

- un punto: verde quando si controlla, blu quando si guarda, giallo quando la pagina si riconnette
- il nome del computer
- il metodo della sessione: **Diretta**, oppure **Tramite relay** con il metodo ③ finché la pagina e il programma non si incontrano direttamente
- chi guarda e chi controlla
- **Assumi il controllo**, quando si può solo guardare
- un piccolo punto per il collegamento video: verde (**Collegamento video: buono**), giallo ambra (**Collegamento video: lento**) o rosso (**Collegamento video: debole**).
  Tenere il mouse su di esso per leggere le parole

A destra ci sono i pulsanti, ciascuno con un'icona. Tenere il mouse su un pulsante per vedere un suggerimento con ciò che il pulsante fa:

| Pulsante | Che cosa fa |
|:--|:--|
| ◁ ○ □ | Solo per un telefono: i pulsanti Indietro, Home e App recenti del telefono |
| ⌨ | Solo per un dispositivo con schermo tattile: mostra o nasconde la tastiera sullo schermo.<br>Un tocco sullo schermo non fa comparire la tastiera |
| ✏️ | Il mouse o il dito disegna sullo schermo del computer remoto e non lo controlla (vedere [Disegnare sullo schermo](#drawing-over-the-screen)).<br>Mentre il disegno è attivo, ➚ disegna frecce, e il pulsante rotondo cambia il colore |
| 🔊 | Attiva o disattiva l'audio del computer remoto sul proprio dispositivo.<br>Disattivato alla connessione |
| 🎤 | Riproduce il proprio microfono attraverso gli altoparlanti del computer remoto.<br>Disattivato alla connessione |
| ⬆ | Invia file dal proprio dispositivo alla cartella Download del computer remoto.<br>Si possono anche rilasciare file e cartelle sullo schermo (vedere [File con trascinamento](#files-by-drag-and-drop)) |
| ⬇ | L'utente remoto sceglie un file, e la pagina lo salva sul proprio dispositivo.<br>Con una cartella di ricezione (vedere sotto) la pagina lo scrive lì |
| 📁 | Apre il pannello dei file: i dischi e le cartelle del computer remoto (vedere [Il pannello dei file](#the-file-panel)).<br>Lo vede solo il visualizzatore che controlla, e solo quando l'utente remoto attiva **Browse** |
| **Intero / 1:1 / %** | Come lo schermo remoto si adatta alla finestra: l'intero schermo, 1:1, oppure lo zoom scelto in percentuale.<br>Vedere l'elenco sotto questa tabella |
| ⛶ | Schermo intero.<br>**Alt+Tab**, il tasto Windows e altri tasti di sistema vanno anche al computer remoto |
| ⋯ | Il pulsante con tre puntini. Apre il menu delle impostazioni che si cambiano solo ogni tanto (vedere sotto) |
| Spina rossa | Disconnette |

Il pulsante **Intero / 1:1 / %** e la vista:

- **Intero**: lo schermo del computer remoto si adatta alla finestra.
- **1:1**: un pixel dello schermo remoto è un pixel del proprio schermo, e il testo è grande come sul computer remoto. Usare questa
  vista per vedere uno schermo grande da uno piccolo. Spostare il puntatore o un dito su un bordo della finestra, e la vista si sposta in quella direzione.
- **%**: lo zoom scelto. Allontanare o avvicinare due dita per ingrandire la vista attorno al punto tra di esse, come in AnyDesk. Il pulsante
  mostra allora lo zoom in percentuale.
- Su un trackpad, un pizzico ingrandisce la vista come fanno due dita.
- Due dita che si muovono insieme spostano una vista ingrandita o una vista 1:1. Quando l'intero schermo è in vista, scorrono sul computer
  remoto.
- Premere il pulsante per passare tra **Intero** e **1:1**. Quando lo si preme dopo uno zoom, si vede di nuovo l'intero schermo.
- Quando cambia la densità di pixel della finestra (lo zoom del browser, oppure la finestra passa a un altro schermo), la vista 1:1
  e **Adatta** la seguono.
- La pagina conserva Intero e 1:1 per la volta successiva.

Il menu ⋯:

| Voce | Che cosa fa |
|:--|:--|
| I numeri in alto | La dimensione del fotogramma, i fotogrammi al secondo, la velocità di rete e quanto durano l'acquisizione, la codifica e la decodifica |
| L'elenco degli schermi | Mostra un altro schermo del computer remoto.<br>Lo schermo su cui lavora l'utente remoto è contrassegnato |
| **Adatta** | La risoluzione del computer remoto segue la dimensione della finestra.<br>Quando lo si disattiva o si esce, la risoluzione torna a ciò che era |
| **Auto · 60 fps** | Imposta il massimo di fotogrammi al secondo che il computer remoto invia.<br>Ogni pressione lo cambia: **30 fps**, poi **60 fps**, poi di nuovo **Auto**.<br>**Auto** segue la frequenza di aggiornamento del proprio schermo, fino a 120.<br>Più fotogrammi sono più fluidi, ma impegnano di più la rete e il computer remoto.<br>La pagina ricorda la scelta |
| **Dati: auto** | Imposta il massimo che il video può usare della propria rete.<br>Ogni pressione lo cambia: **Dati: fino a 8 Mbit/s**, poi 4, 2 e 1 Mbit/s, poi di nuovo **Dati: auto**.<br>In **auto**, il programma segue da solo la velocità della propria rete.<br>La pagina ricorda la scelta |
| **Preleva selezione** | Preleva i file selezionati in un gestore file sul computer remoto, come Esplora file. Selezionarli prima lì.<br>Il punto di arrivo è dove il puntatore si trovava per ultimo sullo schermo. I file arrivano come i file che l'utente remoto ha copiato: vedere **Salva qui** sotto.<br>Quando lì non è selezionato nulla, la barra dice **Nessuna selezione sul computer remoto**.<br>Questa voce la vede solo il visualizzatore che controlla |
| **Cattura file** | Permette all'utente remoto di inviare file al proprio dispositivo con il trascinamento. Mostra una piccola casella in basso a destra sullo schermo del computer remoto. L'utente remoto vi trascina file da una finestra e arrivano al proprio dispositivo. La casella resta per altri rilasci finché non si preme di nuovo la voce: allora dice **Interrompi cattura**.<br>La casella funziona quando il programma è eseguito nella sessione dell'utente che si trova lì. Questa voce la vede solo il visualizzatore che controlla, e solo quando l'utente remoto consente file e appunti |
| **Cartella di ricezione: nessuna** | Sceglie una cartella del proprio dispositivo per i file che il computer remoto invia. La voce mostra allora il nome della cartella dopo **Cartella di ricezione:** (vedere [File con trascinamento](#files-by-drag-and-drop)).<br>**Non usare la cartella di ricezione** dimentica la cartella. Solo Chrome ed Edge su un computer |
| **Scambia Ctrl e Cmd** | Solo su un Mac. Cmd invia Ctrl al computer remoto, e Ctrl invia il tasto Windows. Usare la voce con un computer remoto Windows o Linux, così che Cmd+C copi lì.<br>La pagina ricorda la scelta |
| **Blocca puntatore** | Il mouse sposta senza limiti il puntatore del computer remoto, per giochi e 3D.<br>**Esc** libera il puntatore |
| **Richiedi diritti admin** | Su Windows, all'utente remoto viene chiesto di confermare.<br>Poi si può lavorare anche nei programmi eseguiti come amministratore |
| **Ctrl+Alt+Del** | Invia Ctrl+Alt+Del: la tastiera del proprio dispositivo non può, perché lo prende il suo sistema.<br>Su Windows funziona quando il programma è eseguito come servizio ([Start with Windows](#start-with-windows)) |
| **Privacy: disattiva / attiva** | Windows: lo schermo del computer remoto diventa nero per chi si trova lì, e il suo mouse e la sua tastiera non fanno nulla. Lo si vede e lo si controlla comunque.<br>Si disattiva quando si esce o un altro visualizzatore prende il controllo |
| **Riavvia computer remoto** | Il computer remoto si riavvia dopo la conferma. Il lavoro non salvato nei suoi programmi va perso.<br>Quando il programma è eseguito come servizio, la pagina attende fino a 10 minuti e si riconnette |

Il menu offre solo ciò che l'utente remoto consente ai visualizzatori ([Impostazioni del programma](#settings-of-the-program)).

**Il codec.** Il computer remoto invia video H.265 quando il suo hardware grafico codifica H.265 e il browser lo decodifica.
Altrimenti invia H.264. Non si sceglie: il programma e la pagina si accordano da soli. Quando più visualizzatori guardano uno stesso
schermo, tutti ricevono il codec che ciascuno di loro decodifica.

Su uno schermo stretto, come quello di un telefono, la barra non ha spazio per i pulsanti dei file e per il pulsante dello schermo intero. Questi pulsanti sono
anche nel menu ⋯, e il nome del computer è nel suggerimento del punto.

Inoltre:

- **Tastiera.** Vale il layout di tastiera del computer remoto, come se la propria tastiera fosse collegata al computer remoto.
- **Appunti.** Il testo e le immagini copiati vanno in entrambe le direzioni. Un'immagine va come PNG, fino a 16 MB. Copiare un'immagine sul proprio dispositivo e premere
  **Ctrl+V** nella pagina. L'immagine va negli appunti del computer remoto e viene incollata dove si trova lì il focus. Il browser
  chiede una volta il permesso di leggere gli appunti.
- **File tramite gli appunti, verso il computer remoto.** Copiare file o cartelle nel gestore file del proprio dispositivo e premere
  **Ctrl+V** nella pagina. Vanno negli appunti del computer remoto. Poi l'incolla li mette dove si trova lì il focus, ad esempio
  una cartella in Esplora file o un messaggio in un'app di messaggistica.
- **File tramite gli appunti, dal computer remoto.** Quando l'utente remoto copia file lì, la barra dice quanti, e
  mostra **Salva qui**. Con una cartella di ricezione, i file vanno subito lì. Senza, premere **Salva qui** e scegliere una cartella:
  i file vanno lì, con le loro cartelle. Un browser che non può scrivere in una cartella li scarica invece uno per uno. Un nome già in uso riceve un numero, come nella cartella di ricezione: un file salvato non sostituisce mai un altro.
- **Tocco.** Fino a dieci dita su Windows e su Linux con Wayland.
- **Riconnessione.** Quando la connessione si interrompe, la pagina riprova 10 volte. Il primo tentativo arriva dopo 0,4 secondi, e
  i successivi arrivano a intervalli di 2, 4, 8, 16 e poi 30 secondi. Quando la rete torna, la pagina riprova subito. Mentre la
  scheda è nascosta, la pagina non riprova: riprova quando si mostra la scheda. Dopo un riavvio richiesto, riprova ogni 10 secondi
  per 10 minuti.
- **Scheda nascosta.** Mentre la pagina è in una scheda in secondo piano o in una finestra ridotta a icona, il computer remoto non invia video e non
  spende nulla per esso. L'immagine torna quando si ritorna.
- **Rete lenta.** L'immagine diventa più sgranata invece di rallentare. Il computer remoto abbassa la qualità quando la rete resta
  indietro, e la rialza quando la rete regge. Quando un visualizzatore che è solo smette per un po' di confermare le immagini, il
  programma scarta le immagini in attesa e invia una nuova immagine intera.
- **Rete debole.** Quando il collegamento video resta debole per alcuni secondi, la barra dice `La rete sembra debole: l'immagine
  potrebbe andare a scatti.` una volta in una sessione. Un pulsante accanto, come **Limita i dati a 4 Mbit/s**, imposta il limite
  dei dati un gradino più in basso (vedere **Dati** nel menu ⋯).
- **Un'immagine bloccata.** La pagina controlla il decodificatore video del browser. Quando il decodificatore si blocca o fallisce,
  la pagina ne crea uno nuovo. Quando fallisce ancora e ancora, la pagina si connette di nuovo e lo dice nella barra. Quando H.265
  fallisce, la pagina si connette di nuovo e chiede solo H.264, e lo dice nella barra. Conserva questa scelta per quel computer
  finché non si chiude la scheda.
- **Schermo acceso.** Finché una sessione è attiva e si vede la pagina, lo schermo del dispositivo resta acceso. La pagina lo chiede
  al browser, qualunque sia l'impostazione della batteria del telefono.
- **Tastiera del Mac.** Un tasto premuto con **Cmd** viene rilasciato con **Cmd**, così nessun tasto resta premuto sul computer
  remoto.

<a id="files-by-drag-and-drop"></a>

### File con trascinamento

**Verso il computer remoto.** Trascinare file e cartelle dal proprio gestore file e rilasciarli sullo schermo. Una cartella va con tutti
i suoi file e le sue cartelle, fino a 100 000 file in un solo rilascio. Il primo file di un rilascio ha qualsiasi dimensione. Un file successivo va solo finché i file
del rilascio insieme sono 1 TiB o meno. Quando una cartella non ha file, non ne va nulla. Solo il visualizzatore che
controlla può rilasciare file, e solo quando l'utente remoto consente i file.

- **Il puntatore segue la mano.** Mentre si trascina, il puntatore del computer remoto si muove con il proprio. Vicino al puntatore un'etichetta
  dice dove vanno i file:
  - **Copia in** e un nome: la cartella della finestra di Esplora file, o il desktop, sotto il puntatore.
  - **Copia in Download**: la cartella Download del computer remoto.
  - **Copia in Download** e il nome di un programma tra parentesi, poi **non accetta il trascinamento**: un programma è sotto il
    puntatore, e i file vanno in Download.
  - Nessuna etichetta: lì non si può rilasciare nulla.
- **Dove arrivano i file.** Su Windows, i file vanno nella cartella sotto il puntatore quando si rilasciano. In tutti gli altri casi vanno
  nella cartella Download. Un file non sostituisce mai un altro file: il nuovo riceve un nome come `report (2).txt`.

**Dal computer remoto.** La pagina salva ciò che il computer remoto invia in uno di due modi:

- **Con una cartella di ricezione.** Nel menu ⋯, premere **Cartella di ricezione: nessuna** e scegliere una cartella del proprio dispositivo, una sola volta. La pagina
  conserva la cartella, e la voce del menu ne mostra il nome. La pagina scrive poi ogni file nella cartella a pezzi, e non ne tiene
  alcuna copia in memoria, quindi un file grande non è un problema. Una cartella del computer remoto mantiene le sue cartelle. Un nome già in uso
  riceve un numero: `report (2).txt`. Un trasferimento che non riesce o che si annulla non lascia nessuna parte del file.
  Quando ci si connette di nuovo, il browser può chiedere di consentire la scrittura nella cartella. La voce dice allora **( premere per consentire )**.
  La pagina lo chiede alla prima pressione o al primo tasto nella pagina, oppure si può premere la voce.
- **Senza una cartella di ricezione.** La pagina raccoglie il file in memoria e il browser lo scarica. **Salva qui** chiede una cartella
  ogni volta.

La pagina salva un file del computer remoto solo se sono stati chiesti dei file: con un pulsante, nel pannello dei file, con un incolla o con
**Cattura file** attivo. Un file che arriva senza richiesta viene scartato. Un file che ha più byte di quelli dichiarati dal computer remoto fallisce,
e gli altri file continuano.

La pagina ripulisce ogni nome che il computer remoto invia prima di salvare il file, con una cartella di ricezione o senza: rimuove `\`, `:`, i caratteri di
controllo, i caratteri che invertono il verso del testo e i caratteri senza larghezza, accorcia un nome a 240 caratteri e rifiuta `.` e `..` in un percorso e
un percorso più profondo di 32 cartelle.

**Gruppi di file.** I file di un rilascio, di un incolla o di una cartella vanno come un gruppo. Vanno uno dopo l'altro, e la pagina
non attende la risposta a ogni file. Fino a 64 file e 64 MiB attendono una risposta nello stesso momento. Il computer remoto
risponde nell'ordine dei file. Un file che non riesce fallisce solo lui, e gli altri file proseguono.

Mentre un gruppo va, la riga nella barra dice **File 3 di 12** con il nome e la percentuale. Mostra anche la dimensione del
gruppo e il numero dei file non riusciti. Dopo 2 secondi mostra anche la velocità e il tempo rimasto. Quando nulla si muove per 10
secondi, la riga lo dice. Alla fine la riga dice, ad esempio, **Salvati 11 file, 1 con errore:** e indica il nome e il motivo
dei primi file non riusciti (al massimo tre). **Annulla** nella barra ferma il gruppo e rimuove il file a metà.

Un trasferimento non può iniziare mentre un altro è in corso. La pagina rifiuta allora un rilascio, e la barra dice **Attendere:
un file è in transito.** Anche una cartella che il computer remoto invia arriva come un gruppo. Il gruppo termina quando il
programma dice di aver inviato l'ultimo file.

<a id="the-file-panel"></a>

### Il pannello dei file

Il pannello dei file è un cassetto a sinistra della pagina. Mostra i dischi e le cartelle del computer remoto come fa un gestore file.
Vi si apre una cartella, e i file che si rilasciano vanno esattamente in quella cartella. Non si indovina nulla da ciò che sta sotto il
puntatore sullo schermo.

Il pulsante 📁, oppure **File** nel menu ⋯, apre il pannello. Il pulsante compare solo quando l'utente remoto ha attivato **Browse**
(vedere [Impostazioni del programma](#settings-of-the-program)), quando i file sono consentiti e quando si controlla il computer. Premere il pulsante
**×** o **Esc** per chiudere il pannello. Il pannello resta aperto o chiuso fino alla fine della sessione. Su una pagina stretta il pannello occupa tutta la larghezza.
Mentre il pannello ha il focus, i tasti vanno al pannello e non al computer remoto. Premere sullo schermo per inviare di nuovo i tasti al computer.

- **Il primo livello.** Il pannello mostra le scorciatoie (Desktop, Download, Documenti, Immagini) e i dischi. Un disco mostra la sua
  etichetta e una barra con lo spazio libero e quello totale.
- **Spostarsi.** Premere un nome una volta per selezionarlo, e premerlo due volte, oppure premere **Invio**, per aprire una cartella. **Backspace** o il pulsante ↑
  sale di una cartella, e ← torna indietro. Il percorso sopra l'elenco è una riga di nomi: premerne uno per saltare lì. Premere la parte vuota del percorso, oppure **Ctrl+L**, per digitare un percorso.
  I tasti freccia, **Home**, **End**, **Page Up** e **Page Down** spostano la selezione. Una lettera salta al nome successivo
  che inizia con essa. **Ctrl** e **Shift** selezionano più di un nome; **Ctrl+A** li seleziona tutti. ⟳ o **F5** rilegge la cartella.
- **Cartelle lunghe.** Il pannello chiede 500 nomi alla volta e chiede la parte successiva quando si scorre fino alla fine.
- **Due viste.** L'interruttore in alto a destra nel pannello sceglie la vista. **Vista compatta** mostra un'icona e un nome, in colonne che vanno dall'alto in basso e poi verso destra, come fa la vista Elenco di Esplora file. **Vista tabella** mostra il nome, la dimensione e la data. La pagina ricorda la scelta.
- **File nascosti.** I file nascosti compaiono solo quando **Mostra file nascosti** è attivo. All'inizio è disattivato.
- **Collegamenti.** Un collegamento, una junction o un altro reparse point compare con la sua icona. Il pannello non lo apre mai, e il computer
  remoto non lo segue mai.
- **Nuova cartella.** **Nuova cartella** chiede un nome e crea la cartella nella cartella aperta. Un nome ha una sola parte: non contiene `/` né `\`.
- **Carica.** Rilasciare file e cartelle su una cartella dell'elenco: i file vanno in quella cartella. Rilasciarli sulla parte vuota dell'elenco: vanno nella
  cartella aperta. La cartella sotto la mano ha una cornice, e un'etichetta dice **Copia in** e il suo nome. **Carica file** e
  **Carica cartella** inviano nella cartella aperta. Una cartella va con tutti i suoi file e le sue cartelle, come sullo schermo. Il primo livello non ha
  alcuna cartella aperta: rilasciare su un disco o su una scorciatoia lì. Il pannello mostra ogni file mentre viene inviato. Quando il trasferimento termina, l'elenco viene riletto.
  Quando il computer remoto non può accettare i file nella cartella, il pannello lo dice e non va nessun file.
- **Scarica.** Selezionare file e cartelle e premere **Scarica**, oppure premere due volte un file. Il computer remoto li invia uno dopo
  l'altro, e la pagina li salva come salva gli altri file del computer (vedere [File con trascinamento](#files-by-drag-and-drop)).
  La prima volta, la pagina chiede di scegliere una cartella di ricezione. Una cartella del computer remoto arriva con le sue cartelle. Non si può avviare un altro trasferimento mentre i file arrivano.
  Un disco e un collegamento non si possono scaricare.
  Si possono anche trascinare i nomi selezionati e lasciarli fuori dalla pagina, sul desktop o in una finestra di cartella. Fa lo stesso di **Scarica**.
  Il browser può chiedere la cartella di ricezione solo subito dopo una pressione. Quando non lo fa, la pagina dice di premere **Scarica**.
- **Modifiche sul computer remoto.** Questa parte funziona solo quando l'utente remoto ha attivato **Browse** e **Change** (`--allow modify`).
  Allora compare una seconda riga di pulsanti: **Rinomina**, **Elimina**, **Taglia**, **Copia** e **Incolla**. Agiscono sui nomi selezionati. Il
  pannello esegue una modifica alla volta e rilegge la cartella dopo ciascuna. La barra mostra il risultato, ad esempio **Eliminati 3 elementi**,
  oppure **2 riusciti, 1 non riusciti:** con il nome del primo elemento non riuscito e il motivo. Un disco, un collegamento e un nome con un carattere sostitutivo
  non si possono modificare.
  - **Rinomina (F2).** Il nome diventa un campo, con il nome senza estensione selezionato. **Invio** accetta ed **Esc** annulla.
    Il pannello controlla subito il nuovo nome, con le regole del sistema remoto: né `/` né `\`, nessun carattere di controllo, né `.` né `..`,
    al massimo 255 caratteri. Su Windows ci sono altre regole: nessuno tra `<>:"|?*`, nessun punto o spazio alla fine, nessun nome di dispositivo come `CON`.
    Un nome già presente viene rifiutato.
  - **Elimina (Del).** Il pannello chiede prima conferma, con il numero e i primi nomi. **Annulla** ha il focus. **Sposta nel cestino** manda gli
    elementi nel cestino dell'utente remoto, che può ripristinarli da lì. Nulla viene eliminato in modo definitivo. Quando il cestino non può accettare un elemento,
    questo resta, e il pannello lo dice. Un telefono non ha un cestino, quindi il pannello dice che i file non si possono eliminare dalla pagina.
  - **Taglia, Copia e Incolla (Ctrl+X, Ctrl+C, Ctrl+V).** I nomi sono conservati nella pagina, non negli appunti del proprio dispositivo né del
    computer remoto, e vengono dimenticati alla fine della sessione. Un nome tagliato appare attenuato. **Incolla** mette gli elementi nella cartella
    aperta, oppure nella cartella selezionata, quando si è selezionata una sola cartella. Una cartella non può andare in se stessa.
  - **Trascinamento.** Trascinare un nome, o i nomi selezionati, su una cartella dell'elenco o su un nome del percorso per spostarli lì. Tenere premuto
    **Ctrl** per copiare. La destinazione ha una cornice, e un'etichetta dice **Sposta** o **Copia**. Non è un rilascio di file dal proprio dispositivo: quello carica.
  - **Limiti.** Il pannello invia al massimo 256 nomi alla volta. Un nome già presente nella cartella di destinazione non viene mai sovrascritto: quell'elemento non riesce
    con **esiste già**. Il computer remoto non modifica mai alcuni luoghi, come la radice di un disco, le cartelle di sistema e
    la cartella del programma stesso. Il pannello dice che un elemento simile è protetto.
- **Quando non riesce.** Il pannello lo dice a parole: cartella inesistente, non consentito dal sistema del computer remoto, non è una cartella,
  il percorso è rifiutato, l'utente remoto non lo ha consentito, il computer remoto è occupato, oppure non ha risposto entro 10 secondi.
  **Riprova** chiede di nuovo.

Un nome che il computer remoto non ha potuto accettare così com'è (caratteri di controllo, o più di 255 caratteri) compare con un
carattere sostitutivo e una riga che lo attraversa. Il pannello non ne fa nulla.

<a id="drawing-over-the-screen"></a>

### Disegnare sullo schermo

Per mostrare all'utente remoto dove toccare o quale campo compilare, disegnare sullo schermo remoto invece di spiegare. Premere **✏️** nella
barra. Mentre il disegno è attivo, il mouse o il dito disegna, e il computer remoto non riceve alcun input.

| Chi si connette | L'utente remoto vede |
| --- | --- |
| Disegna una linea | La linea, sopra ogni finestra, mentre la si disegna |
| Tocca o fa clic | Un anello che si propaga in quel punto, che dice "qui" |
| **➚ Freccia** attiva, poi disegna | Una freccia da dove si è iniziato a dove si è lasciato |
| **●** | Cambia il colore: rosso, giallo, verde, blu |

Ogni segno resta per un momento e svanisce da solo in circa 2,5 secondi. I segni lasciano passare il mouse e i tocchi, quindi
l'utente remoto continua a lavorare sotto di essi. Nell'immagine si vedono i segni come li vede l'utente remoto. Ogni visualizzatore può disegnare,
non solo quello che controlla.

Per dare all'utente remoto un valore da digitare, usare gli appunti. Copiare il valore sul proprio dispositivo e premere **Ctrl+V** nella pagina. Poi
l'utente remoto incolla il valore nel campo che il segno indica.

| Computer remoto | I segni |
| --- | --- |
| Windows, macOS | Mostrati sopra tutto |
| Linux con X11 | Mostrati quando è in esecuzione un compositor (GNOME, KDE e la maggior parte dei desktop ne hanno uno) |
| Linux con Wayland | Non mostrati: Wayland non lascia che alcun programma metta una finestra sopra le altre |
| Android | Mostrati sopra le altre app dopo che l'utente remoto ha consentito **Display over other apps**.<br>L'app ha un pulsante per questo |

### Più visualizzatori

Fino a 8 dispositivi che hanno il token possono essere connessi nello stesso momento, e ogni dispositivo mostra lo schermo che ha scelto. Tutti i
visualizzatori vedono lo schermo, e uno solo controlla:

![Più visualizzatori: tutti vedono lo schermo remoto, e uno di loro controlla](../viewers.svg)

La barra mostra quanti visualizzatori guardano e chi controlla. Un visualizzatore che entra controlla subito, e gli altri guardano. Un visualizzatore che
guarda riprende il controllo con **Assumi il controllo**. La tastiera, il mouse, **Adatta**, il microfono, gli appunti e i
file raggiungono il computer remoto solo dal visualizzatore che controlla. Il computer remoto stampa chi entra e chi esce.

### Più computer insieme

Una sola pagina può connettersi a più computer remoti nello stesso momento, ciascuno nella propria scheda, e si dispongono come si preferisce:

| Che cosa si fa | Che cosa accade |
| --- | --- |
| **+** a destra delle schede | Torna il modulo. Incollare il codice di un altro computer, e il computer si apre nella propria scheda accanto agli altri.<br>**← Torna ai computer connessi** ritorna senza connettersi |
| Trascinare una scheda sul bordo di un altro computer | Lo schermo si divide: i due computer affiancati, oppure uno sopra l'altro.<br>Trascinando altre schede, queste dispongono la pagina a mosaico. Si possono spostare i bordi tra di esse |
| Trascinare una scheda sulle schede di un altro gruppo | La scheda si unisce a quel gruppo |
| **▣** | Il gruppo fluttua sopra gli altri, ovunque nella pagina, a qualsiasi dimensione.<br>Premere di nuovo **▣** per rimettere il gruppo tra gli altri |
| **⧉** | Il computer si apre nella propria finestra del browser. Mettere la finestra su un altro monitor, oppure accanto ad altri programmi.<br>Quando si chiude la finestra, il computer torna come scheda.<br>Se il browser blocca la finestra, il browser lo dice: consentire i pop-up per la pagina |
| ✕ su una scheda | Disconnette quel computer |

Una scheda mostra il nome del suo computer, con ⟳ mentre la connessione è persa e la pagina si riconnette.

Solo i computer che si vedono inviano il proprio schermo. Un computer dietro la scheda di un altro computer, o sotto il modulo, non
acquisisce né codifica il proprio schermo, e la sua connessione non trasporta video. Il computer resta connesso e mostra subito il proprio schermo
quando si preme la sua scheda.

<a id="android"></a>

## Android

### Un telefono come computer remoto

L'app `AdHocRemoteDesk.apk` della release è per un telefono o un tablet con Android 10 o successivo. Mostra lo schermo del telefono nella
stessa pagina che si usa per un computer.

1. **Sul telefono**, installare `AdHocRemoteDesk.apk`. Android chiede una volta di consentire le app da questa origine.
2. **Sul telefono**, aprire AdHoc RemoteDesk e scegliere uno dei quattro metodi, come su un computer.
3. **Sul telefono**, premere **Show this screen**.
4. **Sul telefono**, Android chiede se mostrare lo schermo. Scegliere **l'intero schermo** (non una singola app), poi premere **Start**.
   AdHoc RemoteDesk chiede ad Android l'intero schermo.
5. **Sul telefono**, inviare il codice a chi si connette. L'app mette subito il codice negli appunti del telefono, contrassegnato come
   sensibile: Android 13 e successivi non lo mostrano nell'anteprima degli appunti. Se non si copia altro, l'app toglie il codice dagli
   appunti dopo 60 secondi. **Share** sotto il codice lo invia a un'app di messaggistica.

Con il metodo ③ il telefono è subito pronto. Con il metodo ④ attende la risposta della pagina: incollare la risposta nell'app.
**Details** apre ciò che l'app dice su ogni passaggio.

Mentre il telefono mostra il suo schermo, una notifica lo segnala. **Stop** nella notifica o nell'app interrompe la condivisione.

L'app conserva il suo token, come fa il programma, quindi il token nel codice non cambia da un avvio al successivo. Per bloccare
i codici già dati, premere **🔑 New token: the lines given before let nobody in** sotto **Show this screen**. L'app mostra il nuovo codice al successivo avvio.

Che cosa fa il telefono in questa versione:

| Che cosa | Come |
| --- | --- |
| Lo schermo | L'hardware del telefono lo codifica, alla dimensione che il codificatore accetta.<br>Quando il telefono ruota, ruota anche l'immagine nella pagina |
| L'audio | L'audio che le app riproducono, se consentono ad Android di acquisirlo: musica, video, giochi.<br>Le chiamate, mai.<br>Per l'audio, Android chiede il permesso del microfono |
| Le dita e il mouse | Tocchi, scorrimenti, trascinamenti, una pressione lunga, due dita. Il telefono li riceve mentre li si fa, non dopo.<br>Il pulsante sinistro del mouse è un dito, il pulsante destro è **Indietro**, il pulsante centrale è **Home**.<br>La rotellina scorre |
| I pulsanti del telefono | **◁ ○ □** nella barra della pagina: Indietro, Home, App recenti.<br>Anche **Esc** è Indietro |
| La tastiera | Ciò che si digita va nel campo attivo sul telefono, in qualsiasi lingua, perché la pagina invia caratteri, non tasti.<br>Da Android 13, Invio, Backspace, Canc, le frecce, Home e End funzionano nel campo.<br>Prima di Android 13, funzionano solo Invio, Backspace e Canc (Invio da Android 11) |
| Il microfono | Premere **Microfono** nella pagina, e il telefono riproduce la voce sul suo altoparlante.<br>L'app tiene il proprio audio fuori da quello che invia, quindi la voce non torna indietro |
| Testo e immagini dal computer | **Ctrl+V** nella pagina li incolla nel campo attivo sul telefono. Un'immagine entra se l'app sul telefono accetta immagini (un'app di messaggistica lo fa).<br>Se il telefono non consente di controllarlo, restano negli appunti del telefono. Toccare un campo, tenere premuto, poi toccare **Incolla** |
| Testo e immagini verso il computer | **Ctrl+C** o **Ctrl+X** nella pagina copia sul telefono, e la copia va subito negli appunti del computer.<br>Anche l'utente remoto può inviarli:<br>• il testo selezionato in qualsiasi app: **To the computer** nel menu di selezione<br>• testo o un'immagine condivisi con AdHoc RemoteDesk, anche dalla galleria<br>• qualsiasi cosa copiata: **Send the clipboard** nella notifica<br>Poi incollarli sul computer |
| File dal computer | Vanno nella cartella dell'app: `Android/data/org.unirail.adhoc.remotedesk/files/Download` |
| File dal telefono | Premere **Ottieni file** nella pagina. Il telefono mostra il suo selettore di file, l'utente remoto sceglie il file e la pagina lo salva.<br>Solo il visualizzatore che controlla può chiederlo. Il telefono mostra al massimo 2 selettori per volta, per tutti i visualizzatori insieme |

Android consente a un'app di leggere gli appunti solo mentre l'app è in primo piano. Per questo motivo il telefono non invia da solo i suoi appunti:
il testo parte solo quando qualcuno lo invia.

Per il controllo dalla pagina e per i segni, l'utente remoto deve consentire due permessi una sola volta (vedere
[Che cosa consentire sul telefono](#what-to-allow-on-the-phone)). Fino ad allora, il telefono mostra solo il suo schermo, e la barra della pagina dice
**✋ Il telefono non consente ancora il controllo**. Il messaggio scompare non appena l'utente remoto attiva il controllo.

Mentre AdHoc RemoteDesk mostra lo schermo, lo schermo del telefono resta acceso, perché Android interrompe la condivisione quando il telefono si blocca. Se il
telefono si blocca comunque, o qualcuno interrompe la condivisione dalla barra di sistema, il telefono lo segnala con una notifica. Allora aprire
AdHoc RemoteDesk e mostrare di nuovo lo schermo.

**Battery saving** è un'impostazione dell'app: **Off**, **Auto** oppure **On**. Il valore predefinito è **Auto**. Quando il risparmio è attivo, il telefono
invia un'immagine più piccola a 30 fotogrammi al secondo al massimo, e uno schermo che non cambia viene inviato di nuovo dopo 1,5 secondi, non
dopo 0,25 secondi. Il costo è un po' più di ritardo quando lo schermo inizia a cambiare. **Auto** attiva il risparmio quando la batteria è al
20% o meno, oppure quando Battery Saver è attivo, e lo disattiva mentre il telefono si carica. **On** mantiene il risparmio attivo anche mentre il telefono
si carica. Sotto il 10% e senza ricarica, il telefono invia al massimo 15 fotogrammi al secondo. L'app mostra lo stato, e l'icona a forma di foglia nella
barra della pagina lo mostra al visualizzatore. Quando la pagina è nascosta, il telefono ferma il codificatore e il display non gli fornisce immagini.

<a id="what-to-allow-on-the-phone"></a>

### Che cosa consentire sul telefono

L'app ha bisogno di questi permessi:

| Che cosa | A che serve | Quando |
| --- | --- | --- |
| Mostrare lo schermo | L'immagine.<br>Nella finestra di Android, scegliere **l'intero schermo** (non una singola app), poi **Start** | A ogni avvio, perché Android lo chiede ogni volta |
| Microfono, notifiche | L'audio che le app riproducono (Android lo concede come permesso del microfono).<br>La notifica che lo schermo è mostrato | Una volta, al primo avvio |
| Display over other apps | I segni che il visualizzatore disegna | Una volta. Nell'app, **Allow** accanto a **Marks over the screen** apre la pagina di Android. Attivare lì AdHoc RemoteDesk |
| Accessibility: **AdHoc RemoteDesk: control from the page** | Tocchi, scorrimenti, i pulsanti del telefono, la digitazione | Una volta, con i passaggi sotto |
| All files access | Le cartelle dell'intera memoria nel pannello dei file della pagina. Solo quando **Files in the page** è attivo | Una volta. Nell'app, **Allow** accanto a **All files of the phone** apre la pagina di Android. Attivare lì AdHoc RemoteDesk |

L'app mostra ciò che non è ancora consentito sotto **Finish the setup, once**, e nasconde questa sezione quando tutto è consentito. Alcuni
telefoni, Xiaomi tra questi, disattivano il controllo quando si installa una nuova versione dell'app. Allora la riga compare di nuovo: attivare il
controllo come la prima volta.

L'app ha due interruttori per il pannello dei file della pagina. Entrambi sono disattivati all'inizio.

| Interruttore | Che cosa può fare il visualizzatore quando è attivo |
| --- | --- |
| **Files in the page** | Il visualizzatore che controlla il telefono vede le sue cartelle, ne preleva file e vi mette file (l'opzione `--allow browse`). L'app chiede allora **All files access** |
| **Change files in the page** | Il visualizzatore può anche rinominare, spostare e copiare file e cartelle (l'opzione `--allow modify`). L'interruttore funziona solo quando **Files in the page** è attivo. Quando si disattiva **Files in the page**, si disattiva anche questo interruttore |

L'app non può eliminare sul telefono, perché un telefono non ha un cestino che un programma possa usare, e il programma elimina solo in un cestino. Quando il visualizzatore chiede di eliminare un file, il telefono lo conserva e la pagina dice che il file non ha potuto andare nel cestino.

Android consente a un'app di controllare altre app solo come servizio di accessibilità. Ogni produttore di telefoni mette l'elenco di questi servizi in un
posto diverso. Per attivare il controllo, l'utente remoto esegue questi passaggi sul telefono:

1. In AdHoc RemoteDesk, premere **Turn on** accanto a **Control from the page**. Android apre **Accessibility**.
2. Scorrere **Accessibility** fino in fondo, all'elenco dei servizi delle app installate. Su un telefono Xiaomi, questo elenco è
   **Downloaded apps** sotto **Permissions**:

   ![Le impostazioni di Accessibility di un telefono Xiaomi, con Downloaded apps in fondo](../android/accessibility.png)

3. Toccare **AdHoc RemoteDesk: control from the page**. Attivare **Use AdHoc RemoteDesk: control from the page** e consentirlo nella
   finestra che si apre. L'interruttore è allora attivo:

   ![Il servizio di controllo di AdHoc RemoteDesk con il suo interruttore attivato](../android/control-on.png)

   L'interruttore della scorciatoia sotto di esso non serve. Quell'interruttore mette solo un pulsante di accessibilità sullo schermo.

4. Se l'interruttore è grigio e Android dice che l'impostazione è limitata, consentire prima le impostazioni limitate per l'app. Android
   lo richiede per un'app installata da un file. Aprire **Settings → Apps → AdHoc RemoteDesk**, toccare **⋮** in alto a destra, toccare
   **Allow restricted settings**, e tornare al passaggio 1.

Se l'elenco dei servizi non è dove dice il passaggio 2, cercarlo in base al produttore del telefono:

<details>
<summary>Dove ogni produttore di telefoni mette l'elenco dei servizi</summary>

| Telefono | L'elenco dei servizi in Accessibility |
| --- | --- |
| Xiaomi, Redmi, POCO (HyperOS, MIUI) | Scheda **General**, in fondo: **Permissions → Downloaded apps** |
| Google Pixel, Motorola, Nokia: Android come lo fa Google | **Downloaded apps** (Android 12 e precedenti: **Installed services**) |
| Samsung (One UI) | **Installed apps** |
| OnePlus, OPPO, realme (OxygenOS, ColorOS) | **Downloaded apps** |
| vivo (OriginOS, Funtouch OS) | **Installed services** |
| Honor, Huawei (MagicOS, EMUI) | **Installed services** |

Il percorso di Xiaomi è il percorso di HyperOS su Android 16. Gli altri nomi sono come li mostra ogni sistema, e una nuova versione di un
sistema può spostarli.

</details>

Se ancora non si trova un'impostazione, usare la ricerca in **Settings** (la lente in alto) con queste parole:

| Da trovare | Le parole da cercare |
| --- | --- |
| Il servizio stesso | AdHoc RemoteDesk |
| L'elenco dei servizi | Downloaded apps, Installed services, Installed apps |
| L'interruttore grigio | Allow restricted settings |
| I segni | Display over other apps |

Oppure premere **How on this phone?** sotto la riga nell'app. Il browser del telefono cerca allora sul web come fare, con il
produttore del telefono e la versione di Android tra le parole di ricerca.

<a id="a-phone-as-your-device"></a>

### Un telefono come proprio dispositivo

La pagina funziona in Chrome su un telefono o un tablet come su un computer. Scaricare `AdHocRemoteDesk.html` dalla release sul
telefono, aprirlo in Chrome e incollare il codice del computer remoto. Allora le dita funzionano così:

| Sul proprio telefono | Sul computer remoto |
|:--|:--|
| Tocco, trascinamento, pressione lunga | Tocco su Windows e su Linux con Wayland.<br>Il mouse su macOS e su Linux con X11 |
| Tocco, poi subito tocco prolungato nello stesso punto | Il pulsante destro del mouse in quel punto: il menu di ciò che il tocco ha selezionato |
| Due dita che si muovono insieme | Quando la vista è ingrandita o a 1:1, spostano la vista sul proprio telefono.<br>Quando l'intero schermo è in vista, scorrono sul computer remoto |
| Due dita che si allontanano o si avvicinano | Ingrandiscono la vista sul proprio telefono, non sul computer remoto |
| Un dito su un bordo, quando la vista è a 1:1 o ingrandita | La vista si sposta in quella direzione |
| Toccare il campo, ⌨ nella barra, poi digitare | Compare la tastiera del telefono e digita il testo dove il computer remoto ha il cursore. ⌨ di nuovo nasconde la tastiera.<br>Lo schermo remoto sale con la tastiera e mantiene la sua dimensione, quindi il campo toccato resta sopra la tastiera.<br>Un tocco sullo schermo non fa comparire la tastiera |
| ✏️, poi un dito | Disegna sullo schermo del computer remoto |
| ⌘ nella barra | Mostra una riga dei tasti che un telefono non ha, sotto la barra: Ctrl, Alt, Shift, Win, Ctrl+Alt+Del, Esc, Tab, Del, le frecce, Home, End, PgUp, PgDn, F1-F12, PrtSc |

La barra si adatta allo schermo stretto. I file e lo schermo intero sono nel suo menu ⋯. La maniglia della barra nasconde la barra, così lo schermo
remoto riempie tutto lo schermo del telefono.

Nella riga dei tasti, Ctrl, Alt, Shift e Win restano premuti fino al tasto successivo. Toccare **Ctrl**, poi **C** sulla tastiera del telefono, e
il computer remoto riceve Ctrl+C. Toccare di nuovo un tasto tenuto premuto per rilasciarlo. La riga scorre lateralmente per i tasti dopo F1.

<a id="options-of-the-program"></a>
<a id="program-options"></a>

## Opzioni del programma

Quando si avvia il programma senza opzioni (con un doppio clic), questo chiede nella sua finestra ciò che gli serve. Conserva le risposte in
`adhoc-remotedesk.settings` accanto a sé. Con le opzioni, il programma non chiede nulla, quindi si può avviare da una console, da uno script o da un
servizio.

| Opzione | Predefinito | Che cosa fa |
|:--|:--|:--|
| `--listen <address:port>` | `0.0.0.0:8765` | Dove il programma attende la pagina con i metodi ① e ② |
| `--token <token>` | la variabile `RDP_TOKEN`, altrimenti il token in `adhoc-remotedesk.settings` | Il token che la pagina deve fornire.<br>Se `adhoc-remotedesk.settings` non ha un token, il programma ne crea uno e lo conserva lì |
| `--key <file>` | `host.key` accanto al programma | La chiave del computer remoto. La pagina riconosce il computer da questa chiave |
| `--software` | | Windows: il processore codifica il video, anche quando la scheda grafica potrebbe farlo. Il video è allora H.264.<br>Uno schermo con un lato superiore a 4096 pixel viene allora inviato a metà della sua dimensione |
| `--gdi` | | Windows: il programma copia lo schermo con GDI, non con la duplicazione di DXGI, e il processore codifica il video, come con `--software`. Lo fa da solo quando la duplicazione non si avvia (una macchina virtuale senza scheda grafica, una sessione remota, un driver che non la ha).<br>GDI è più lento: uno schermo di 4K o più dà meno fotogrammi al secondo. La variabile `RDP_GDI=1` fa lo stesso |
| `--relay <the line of the relay>` | porta `40000` | Metodo ③: il programma incontra la pagina attraverso questo relay con AdHoc Relay.<br>Indicare il codice del relay tra virgolette, come lo copia la pagina di AdHoc Relay sul router.<br>La forma del codice è sotto la tabella |
| `--relay-password <16 characters>` | la variabile `RDP_RELAY_PASSWORD` | La password o la chiave del relay, quando il codice di `--relay` non ne ha |
| `--forward <port>` oppure `--forward <address:port>` | | Solo con `--relay`.<br>Il relay conduce a questa porta del computer remoto, ad esempio `3389` (Desktop remoto di Windows), oppure a un indirizzo:porta nella sua rete. Non conduce ad AdHoc RemoteDesk.<br>Vedere [Il relay per altri server](#relay) |
| `--direct` | | Metodo ④.<br>Prima il programma chiede al router di aprire la porta `--listen` verso questo computer, per un solo codice.<br>Se il router non la apre, il programma incontra la pagina tramite WebRTC, e il codice della pagina si incolla nella finestra del programma.<br>Per tutto il tempo, il programma attende anche a `--listen` per i metodi ① e ②.<br>Non si può usare insieme a `--relay` |
| `--deny <what>` | | Ciò che i visualizzatori non possono fare, separato da virgole: `input`, `clipboard`, `files`, `sound`, `microphone`, `privacy`, `restart`.<br>Ad esempio, `--deny files,restart` |
| `--allow <what>` | | Ciò che i visualizzatori possono fare solo quando lo si consente, separato da virgole. I nomi sono `browse` e `modify`.<br>`browse`: un visualizzatore che controlla il computer può elencarne i dischi e le cartelle, creare una cartella, prelevarne un file o una cartella e scegliere la cartella per i file che invia. Richiede `files`, quindi `--deny files` lo blocca.<br>`modify`: il visualizzatore può anche rinominare, spostare, copiare ed eliminare (nel cestino) ciò che vede. Richiede `browse`.<br>Il programma lo fa con i diritti dell'utente alla console.<br>Ad esempio, `--allow browse,modify` |
| `--lang <code>` | la lingua scelta nel menu, altrimenti la lingua del sistema | La lingua dei testi del programma: `en`, `zh-CN`, `zh-TW`, `ja`, `ko`, `de`, `fr`, `es`, `pt` oppure `it`.<br>`--lang auto` adotta la lingua del sistema, e non quella scelta nel menu.<br>Il menu fa lo stesso con **6**, e conserva la scelta. Le righe dell'attività sui file restano in inglese |
| `--install`, `--uninstall` | | Windows, come amministratore: crea il servizio che avvia il programma con Windows, oppure lo rimuove. Il servizio prende le impostazioni di `adhoc-remotedesk.settings` accanto al programma. Il menu fa lo stesso con **5**, poi **8** ([Start with Windows](#start-with-windows)) |

Il codice di `--relay`:

- Prima del primo 👉 c'è la password del relay, oppure la chiave di una porta fissa o di un utente.
- Dopo `:` c'è la porta delle richieste del relay, quando non è 40000.
- Si può tralasciare il 👉 finale.
- Se l'indirizzo del relay cambia, il codice ha 🌐 al posto del primo 👉, e il programma legge l'indirizzo del relay:
  - Ogni parte tra due 🌐 è una chiave di lettura, 👉, il relay presso cui il programma legge l'indirizzo, `:` e la porta di quel relay.
  - Dopo l'ultimo 🌐 c'è la porta delle richieste del relay attraverso cui ci si connette.
- Si può digitare 👉 come `>` e 🌐 come `@`.

Esempi:

```text
adhoc-remotedesk --token MySecretToken2026          a token of your own, not the kept one
adhoc-remotedesk --listen 192.168.1.20:9000         only in the local network, on port 9000
adhoc-remotedesk --relay 'Tr7kQ2xZp4Lm9sWd👉router.example.org:20000👉'                      a relay whose port of requests is 20000
adhoc-remotedesk --relay 'Fx2pL8wNq7Rk3mZa👉router.example.org:40000👉'                      the key of a fixed port of it: the same line at every start
adhoc-remotedesk --relay 'Tr7kQ2xZp4Lm9sWd🌐Rk8mP2qLx3Vb7NtY👉198.51.100.9:40000🌐40000👉'  its address changes: read at 198.51.100.9
```

<a id="safety"></a>

## Sicurezza

**Il token**

- Entra solo chi ha il token.
- Dopo 5 token errati di seguito da un indirizzo, il computer remoto non lascia più entrare quell'indirizzo per un minuto. Un token giusto azzera il conteggio del
  suo indirizzo. Il conteggio di un indirizzo ricomincia dopo 10 minuti senza un token errato. Un indirizzo IPv6 conta con i suoi primi 64 bit (la sua rete /64),
  perché un computer può usare qualsiasi indirizzo di quella rete.
- Le pagine che incontrano il programma tramite WebRTC (metodo ④ con due codici, e metodo ③ dopo che la sessione è passata al percorso diretto) arrivano
  dall'indirizzo del programma stesso, quindi condividono un solo conteggio. Il limite di connessioni di un indirizzo non vale per loro.
- Finché i token errati dell'ultimo minuto, di tutti gli indirizzi insieme, sono 200 o più, il computer remoto non lascia entrare nessuno.
- Il programma accetta al massimo 64 connessioni per volta, 16 delle quali da un indirizzo, e 40 nuove connessioni da un indirizzo in 10 secondi. Chiude una
  connessione che non ha fatto l'accesso dopo 45 secondi.
- Il programma crea il token al primo avvio e lo conserva, quindi il codice non cambia. `--token` indica un altro token.
- `adhoc-remotedesk.settings` accanto al programma conserva il token come testo semplice. Su Linux e macOS, il programma crea questo file, e il file della chiave,
  solo per il suo proprietario. Con il servizio su Windows, solo il sistema e gli amministratori possono leggerli. Negli altri casi, chiunque possa leggere la cartella
  del programma può leggere il token.
- Per bloccare tutti i codici dati prima, premere **5**, poi **9** ([New token](#new-token)).
- I codici con il token passano per gli appunti. La cronologia degli appunti (su Windows, **Win+V**) o degli appunti condivisi tra
  dispositivi li conserva. L'app del telefono contrassegna il codice come sensibile e lo toglie dopo 60 secondi.
- La pagina conserva [i propri computer](#your-computers) nel suo browser, con i loro codici e token. Chiunque usi quel browser può
  connettersi a essi finché il programma lì in esecuzione ha lo stesso token.
- ✕ accanto a un computer nell'elenco fa sì che la pagina lo dimentichi.

**La chiave**

- La pagina controlla la chiave del computer remoto.
- Se a un indirizzo che la pagina conosce risponde una chiave diversa, la pagina la rifiuta, perché lì potrebbe rispondere qualcun altro.

**Cifratura**

- Tutto ciò che passa tra il proprio dispositivo e il computer remoto è cifrato con [Noise](https://noiseprotocol.org/).
- I router lungo il percorso e il relay fanno passare i dati senza leggerli.

**Il relay**

- `adhoc-remotedesk.settings` accanto al programma conserva la password del relay come testo semplice, a parte l'indirizzo del relay.
- Quel file ha la protezione detta sopra per il token: chiunque possa leggerlo può leggere quella password.
- La password o la chiave del relay non viaggia mai sulla rete. Il programma indica la password o la chiave con il suo id e firma con essa.
- Il programma accetta solo le risposte firmate dalla chiave.
- Il relay dà la porta di incontro solo all'id del programma: 8 byte casuali, nuovi a ogni avvio.
- Il relay dà una porta fissa solo alla sua chiave.
- Solo l'indirizzo da cui il programma ha inviato la sua richiesta può aprire la porta di incontro.
- Chiunque raggiunga la porta di incontro ha comunque bisogno del token.
- Con `--forward`, il relay conduce direttamente al server indicato. Chiunque chiami la porta di incontro raggiunge quel server, senza
  alcun token di AdHoc RemoteDesk.
- L'accesso proprio di quel server è allora la sua unica protezione. Vedere [Il relay per altri server](#relay).

> [!WARNING]
> Dare al server dietro `--forward` un accesso difficile da indovinare, perché qualcuno proverà a indovinarlo. Per Desktop remoto di
> Windows, usare una password lunga e solo sua, di 16 caratteri o più.

**Metodo ④**

- Con un solo codice, il router apre la porta del programma verso Internet finché il programma è in esecuzione, come con il metodo ②.
- Allora entra solo chi ha il token, e la porta si chiude quando il programma si ferma.
- Con due codici, la risposta del programma contiene il token, e la risposta va solo alla persona che ha inviato il codice.
- I server STUN conoscono gli indirizzi di entrambi i lati e nient'altro.
- I dati vanno direttamente tra i due lati, cifrati due volte: da DTLS, e da Noise al suo interno.

**Il telefono**

- L'app controlla il telefono solo mentre mostra il suo schermo, e solo per il visualizzatore con il token.
- Il servizio di accessibilità dell'app non fa nient'altro.
- L'utente remoto può disattivare il servizio nelle impostazioni del telefono in qualsiasi momento.
- L'app mette il codice, che contiene il token, negli appunti contrassegnato come sensibile, e lo toglie dopo 60 secondi se è ancora lì.
- Solo l'app stessa può far inviare al telefono i propri appunti al computer. Nessun'altra app può farlo.
- L'app tiene il proprio audio fuori da quello che invia, quindi il microfono della pagina non torna alla pagina.

**Che cosa decide l'utente remoto**

- L'utente remoto sceglie che cosa possono fare i visualizzatori ([Impostazioni del programma](#settings-of-the-program)). Il programma rifiuta ciò che
  è disattivato, qualunque cosa chieda una pagina.
- La privacy si disattiva da sola quando il visualizzatore che l'ha attivata se ne va, o non controlla più.
- Il pannello dei file è disattivato finché l'utente remoto non lo consente (`--allow browse`, oppure **0** nelle impostazioni). Allora un visualizzatore che controlla
  il computer può leggere e scrivere ovunque possa farlo l'utente alla console, e da nessun'altra parte. Con il servizio, il programma agisce come
  l'utente che ha effettuato l'accesso alla console. Se nessuno ha effettuato l'accesso, il pannello rifiuta.
- Il pannello mostra un collegamento (un collegamento simbolico, una junction o un altro reparse point) e non vi entra mai. Il programma rifiuta un percorso
  che passa attraverso un collegamento.
- La modifica dei file è disattivata finché l'utente remoto non la consente a sua volta (`--allow modify`, oppure **m** nelle impostazioni). Il programma non
  sovrascrive un file: un nome già presente fa fallire quell'elemento. Non modifica la radice di un disco, le cartelle di
  sistema, la cartella del programma e i suoi file di chiave e impostazioni. L'eliminazione sposta l'elemento nel cestino e non lo elimina mai in modo
  definitivo. Quando il cestino non può accettare l'elemento, l'elemento resta.
- Il programma scrive ogni uso del pannello nella sua finestra come una riga con l'ora: chi ha elencato che cosa, chi ha prelevato che cosa, chi ha scelto una
  cartella, chi ha modificato che cosa, e ogni rifiuto ([File activity](#file-activity)).

**Il servizio di Windows**

- Il servizio esegue il programma come sistema, quindi il visualizzatore raggiunge la schermata di accesso e le richieste di Windows (UAC). Chiunque
  abbia il codice e il suo token entra in qualsiasi momento, senza nessuno al computer remoto. Tenere il codice riservato.
- Il servizio conserva una copia di `adhoc-remotedesk.settings` nella sua cartella. Per cambiare il token, premere **5**, poi **9**, e disattivare
  e riattivare il servizio con **8**. L'utente remoto invia allora il nuovo codice.
- Il servizio conserva `host.key`, `adhoc-remotedesk.settings` e il file del codice nella sua cartella solo per il sistema e gli amministratori. Gli altri utenti del
  computer non possono leggerli.
- **Richiedi diritti admin** avvia di nuovo il programma come amministratore. Il programma consegna il token e la password del relay al nuovo processo in un file
  temporaneo, che il nuovo processo legge e rimuove, e non nella riga di comando, che altri programmi del computer possono leggere.
- **Ctrl+Alt+Del** usa la libreria `sas.dll` di Windows. Il programma la carica solo dalla cartella `System32`.
- Il servizio non mostra alcuna finestra: l'utente remoto non vede notizie su chi si connette né alcuna riga dell'attività sui file. Il suo registro è `adhoc-remotedesk-service.log`, in
  `C:\Program Files\AdHoc RemoteDesk`.
- I file incollati dalla pagina vanno in `C:\ProgramData\AdHoc RemoteDesk\pasted`, dove ogni utente del computer può leggerli. Il
  programma conserva lì gli ultimi due incolla e rimuove quelli più vecchi.

<a id="when-something-goes-wrong"></a>

## Quando qualcosa non va

Se il programma va in crash su Windows, la sua finestra mostra che cosa è andato storto e resta aperta finché non si preme **Invio**. Il programma
scrive anche il rapporto in `adhoc-remotedesk-crash.log` accanto al programma, oppure in `%TEMP%` se non può scrivere accanto a sé. Il rapporto
indica:

- che cosa non è riuscito,
- la libreria in cui non è riuscito,
- le chiamate che hanno portato fin lì.

Se quella libreria non è nella cartella del programma, appartiene a Windows o a un altro programma, come una VPN o un antivirus. Se
non appartiene a Windows, disattivare quell'altro programma e avviare di nuovo AdHoc RemoteDesk. Se la finestra dice che la libreria
è un layered provider di Winsock (un LSP), disattivare l'altro programma non aiuta. Eseguire i passaggi indicati dalla finestra.
Quando si segnala un crash, allegare il file di registro.

Le tabelle seguenti elencano ciò che si può vedere nella pagina, nella finestra del programma e su un telefono. La pagina mostra i suoi messaggi sotto
l'immagine, accanto alle sue parti, oppure nella sua barra.

**Qualsiasi metodo**

| La pagina dice | Perché | Che cosa fare |
|:--|:--|:--|
| `Il computer remoto non risponde` | L'indirizzo non raggiunge il computer remoto, oppure il programma non è in esecuzione lì | Controllare l'indirizzo e la porta.<br>Da un'altra rete, usare il metodo ②, ③ o ④ |
| `Rifiutato: token errato.` | Il token non corrisponde | Copiare di nuovo il token.<br>Per il metodo ③, copiare di nuovo l'intero codice |
| `Rifiutato: troppi token errati` | 5 token errati di seguito dal proprio indirizzo, o moltissimi token errati da tutti gli indirizzi | Attendere un minuto |
| `Rifiutato: il computer remoto ha già il massimo di visualizzatori.` | 8 visualizzatori sono già connessi | Attendere che un visualizzatore se ne vada |
| `Il computer remoto risponde con un'altra chiave` | Il computer remoto ha un nuovo file di chiave, oppure a quell'indirizzo risponde un altro computer | Se la chiave è cambiata di proposito, premere **Dimentica la chiave di questo computer** |
| `Questo non è un codice del computer remoto: …` | Nel campo sulla freccia è stato incollato qualcos'altro | Incollare l'intero codice stampato dal programma, ad esempio `192.168.1.20:8765/K7QM2XHP9RTA4WZD8CNE-24NDRCK9` |
| `Manca il token: …` | Il campo ha solo l'indirizzo, senza `/` e il token | Incollare l'intero codice stampato dal programma |

**Metodo ③**

| Che cosa si vede | Perché | Che cosa fare |
|:--|:--|:--|
| La pagina non entra, e il programma attende | Il codice proviene da un avvio precedente del programma.<br>Oppure il computer remoto è andato in stop per un minuto o più, e il relay non conserva più la sua porta | L'utente remoto avvia di nuovo il programma e invia il nuovo codice.<br>L'utente remoto disattiva lo stop |
| Il programma dice `AdHoc Relay: no port of meeting from …` | Una password o una chiave errata.<br>Oppure una porta delle richieste errata (un codice di una porta fissa con la propria porta al suo interno).<br>Oppure il relay blocca l'indirizzo del computer remoto dopo chiavi errate | Copiare di nuovo il codice del relay dalla pagina di AdHoc Relay sul router, perché la sua password o la sua porta possono cambiare.<br>Vedere [AdHoc Relay](https://github.com/AdHoc-Protocol/AdHocRelay#when-something-goes-wrong) |
| Diverse riconnessioni rapide, poi nessuna connessione | AdHoc Relay blocca un indirizzo per 10 minuti dopo 5 connessioni più brevi di 20 secondi dallo stesso indirizzo e dalla stessa porta. Diverse riconnessioni rapide di seguito possono raggiungere questo limite | Attendere 10 minuti.<br>Oppure usare un'altra via |

**Metodo ④, nella pagina**

| La pagina dice | Perché | Che cosa fare |
|:--|:--|:--|
| `Connessione diretta: questo dispositivo e il computer remoto non si incontreranno direttamente` | La rete del proprio dispositivo gli assegna una nuova porta per ogni indirizzo, come fanno le reti mobili. Il router del computer remoto lascia entrare solo ciò che ha richiesto.<br>La pagina lo scopre quando crea il suo codice, e il programma lo scopre al suo avvio, prima dell'incontro | Usare il metodo ③.<br>Oppure collegare il proprio dispositivo al Wi-Fi.<br>Oppure inoltrare una porta al computer remoto sul suo router |
| `Connessione diretta: il computer remoto non ha risposto ad alcun controllo` | Il router del computer remoto, o un firewall sul computer remoto, non lascia entrare nulla che il computer remoto non abbia richiesto.<br>Sopra questo messaggio, il registro mostra ogni indirizzo del computer remoto, i controlli inviati lì e i controlli ai quali è stato risposto | Usare il metodo ③.<br>Oppure inoltrare una porta al computer remoto sul suo router |
| `Connessione diretta: i controlli del computer remoto sono arrivati, nessuna sua risposta` | Qualcosa tra il proprio dispositivo e il computer remoto lascia passare il traffico in una sola direzione | Usare il metodo ③ |
| `Connessione diretta: gli indirizzi si sono incontrati, il canale cifrato non si è aperto` | Il programma ha rinunciato a questo incontro perché è stato fermato, sono passati 15 minuti, oppure la risposta riguarda un codice precedente | Premere **Crea codice** e inviare il nuovo codice |
| `Questa risposta riguarda un codice creato prima: …` | È arrivata una risposta (`rd1a.…`), ma questa pagina non ha creato un codice, perché qualcuno ha ricaricato la pagina dopo che aveva creato il codice | Premere **Crea codice** e inviare il nuovo codice |
| `Connessione diretta persa: crearne una nuova.` | La connessione del metodo ④ si è interrotta | Premere **Crea codice** e inviare il nuovo codice |
| La riga delle statistiche sulla pagina termina con `puntatore e suono: flusso` | Il canale dei datagrammi non è aperto. Il browser non supporta i canali dati WebRTC, oppure la pagina e il programma non sono della stessa versione | Usare un browser che supporta i canali dati WebRTC.<br>Usare la pagina che fornisce il programma.<br>Non si perde nulla: la sessione funziona sul flusso |

**Metodo ④, nella finestra del programma**

| Che cosa si vede | Perché | Che cosa fare |
|:--|:--|:--|
| Il programma dice `Not a line of the page` | Nella finestra del programma è stato incollato qualcos'altro | Incollare l'intero codice della pagina, `rd1o.…` |
| Il programma dice `None of the 11 public STUN servers answers` all'avvio, oppure `No public STUN server answered` a un incontro | Il computer remoto non raggiunge alcun server STUN. Non ha Internet, oppure un firewall blocca UDP | Solo una pagina nella stessa rete può allora incontrare il computer remoto.<br>Usare il metodo ① o ③ |
| Il programma non mostra alcun codice proprio e chiede subito il codice della pagina | Il router non parla UPnP, NAT-PMP o PCP, oppure li ha disattivati.<br>Oppure il router è dietro il NAT del provider (CGNAT) o dietro un altro router | Usare [due codici](#way-4-two).<br>Oppure attivare UPnP nelle impostazioni del router.<br>Oppure usare il metodo ③ |
| Il programma dice `The router gave another port` | Il router si è riavviato e ha dato una nuova porta | Inviare il nuovo codice che il programma mostra |
| Il codice per Internet non si connette dalla stessa rete | Il router non rimanda le connessioni al proprio indirizzo all'interno della rete | In quella rete, premere **1** nella pagina.<br>Incollare il codice per Internet con l'indirizzo del computer remoto in quella rete e la porta 8765: vedere [Un codice](#way-4-one) |
| Il programma dice `The router of this computer is strict` all'avvio | Il NAT del router assegna una porta diversa per ogni server | Una pagina in una casa o in un ufficio incontra il computer remoto.<br>Un telefono in una rete mobile ha bisogno del metodo ③ |
| Il programma dice `The router of this computer lets in only what it asked for` all'avvio | Il router scarta il traffico da un indirizzo e una porta ai quali il computer remoto non ha inviato nulla. I server STUN hanno risposto da un altro dei loro indirizzi, come richiesto dal programma, e non è passato nulla | Lo stesso della riga precedente.<br>Una pagina in una casa o in un ufficio incontra il computer remoto.<br>Un telefono in una rete mobile ha bisogno del metodo ③ |
| Il programma dice `This page will not meet this computer directly` | Il router è come nelle due righe precedenti, e la rete della pagina le assegna una nuova porta per ogni indirizzo | Usare il metodo ③, oppure la pagina sul Wi-Fi |

**La pagina**

| Che cosa si vede | Perché | Che cosa fare |
|:--|:--|:--|
| La pagina aperta da un sito `https://` non si connette | Una pagina simile può connettersi solo a `wss://`, ma il programma parla `ws://` (cifra da sé) | Aprire la pagina dal disco o da un sito `http://` |
| L'accesso non riesce, e la pagina dice che la connessione è chiusa | La pagina e il programma sono di versioni diverse, e non funzionano insieme | Usare la pagina che il programma fornisce, perché il programma serve la propria pagina.<br>Una copia salvata del file della pagina deve essere della stessa versione del programma |
| Una bassa frequenza di fotogrammi su uno schermo grande | La scheda grafica del computer remoto non ha un codificatore video | Attivare **Adatta** e rimpicciolire la finestra |

**Un telefono**

| Che cosa si vede | Perché | Che cosa fare |
|:--|:--|:--|
| `✋ Il telefono non consente ancora il controllo` | Il controllo è disattivato nelle impostazioni di accessibilità del telefono.<br>Alcuni telefoni, Xiaomi tra questi, lo disattivano quando si installa una nuova versione dell'app | L'utente remoto lo attiva, vedere [Che cosa consentire sul telefono](#what-to-allow-on-the-phone) |
| L'interruttore del controllo è grigio | Android limita un'app installata da un file | **Settings → Apps → AdHoc RemoteDesk → ⋮ → Allow restricted settings**, poi attivare l'interruttore |
| La pagina non mostra più lo schermo del telefono | Il telefono si è bloccato, oppure qualcuno ha interrotto la condivisione dalla barra di sistema. La notifica dell'app lo segnala | Aprire AdHoc RemoteDesk sul telefono e premere di nuovo **Show this screen** |
| I segni non compaiono | **Display over other apps** è disattivato per AdHoc RemoteDesk | Nell'app, premere **Allow** accanto a **Marks over the screen** |
| Un'immagine incollata non compare | L'app in primo piano non accetta immagini in quel campo | Incollare l'immagine in un'app che accetta immagini, ad esempio un'app di messaggistica o di note |
| Lo schermo di un'app è nero nella pagina | L'app nasconde il proprio schermo dall'acquisizione, ad esempio un'app bancaria, di pagamento o di password | Nulla aiuta, perché Android non lascia che alcun programma veda quello schermo |

<a id="limits"></a>

## Limiti

**Computer**

- Senza il servizio, il programma non può raggiungere la schermata di accesso, Ctrl+Alt+Del né le conferme di Windows (UAC), perché
  viene eseguito nella sessione dell'utente remoto. Con il servizio ([Start with Windows](#start-with-windows)) può.
- Il servizio esiste solo per Windows. Su Linux e macOS, il programma non si avvia da solo con il sistema.
- La privacy esiste solo da Windows 10, versione 2004, in poi.
- Il programma impedisce da solo al computer di andare in stop mentre è in esecuzione. Uno stop richiesto a mano, o un coperchio chiuso, non può impedirli:
  un computer in stop non lascia entrare nessuno, ma Wake-on-LAN può riattivarlo.
- Su Linux, la scheda grafica codifica il video quando il suo driver offre VA-API. Senza VA-API, lo codifica il processore, quindi uno
  schermo grande ottiene meno fotogrammi al secondo. Windows fa lo stesso quando la scheda grafica non ha un codificatore video.
- Su Windows, il programma disattiva la modalità QuickEdit della sua console finché è in esecuzione, e la riattiva quando il programma termina. Quindi un clic o una
  selezione con il mouse nella finestra non ferma il programma.
- Su Linux con Wayland, **Adatta** non fa nulla e i segni non compaiono.
- Su Linux con X11 e su macOS, il tocco funziona come il mouse.
- Il proprio microfono viene riprodotto dagli altoparlanti del computer remoto, quindi i programmi sul computer remoto non lo sentono come
  microfono.
- Su Linux, un'immagine copiata sul computer remoto raggiunge la pagina entro un secondo, perché il programma controlla gli appunti
  a intervalli.

**Il pannello dei file: modifiche**

- Una richiesta modifica al massimo 256 elementi. Un visualizzatore ha una sola modifica alla volta, e una modifica che dura più di 10 minuti viene interrotta.
- Una modifica non sovrascrive mai. Uno spostamento o una copia in una cartella dove il nome è già presente fallisce per quell'elemento.
- Una cartella non può andare in se stessa. Un collegamento, una junction e un altro reparse point non vengono seguiti: la copia di una cartella che ne ha uno
  al suo interno fallisce, e il programma rimuove ciò che aveva copiato.
- Uno spostamento da un disco a un altro è una copia, un controllo del numero e dei byte, e poi l'eliminazione dell'originale nel cestino.
  Quando il cestino rifiuta, il programma rimuove la copia e l'originale resta.
- Su Windows, Elimina usa il cestino del disco dell'elemento. L'elemento deve trovarsi su un disco fisso, il suo percorso deve essere più breve
  di 259 caratteri (le altre azioni del pannello accettano percorsi fino a 4096 caratteri, vedere sotto), il cestino deve essere
  attivo e l'elemento deve starci. Dopo la chiamata il programma controlla che l'elemento sia
  sparito e che il cestino ne abbia una registrazione. Quando un controllo non riesce, la risposta è un errore, e il programma non elimina mai in modo definitivo.
  Il controllo può non funzionare quando il programma è eseguito come servizio di Windows, perché la shell di Windows non supporta i servizi.
- Su Linux, macOS e Android, uno spostamento che non deve sovrascrivere controlla prima il nome e poi sposta, quindi un file creato in quel momento
  da un altro programma può essere sovrascritto.
- Un telefono non ha un cestino, quindi Elimina non funziona su di esso.

**Telefoni**

- Il telefono richiede Android 10 o successivo. Android chiede il permesso di mostrare lo schermo a ogni avvio e interrompe la condivisione quando
  il telefono si blocca.
- La schermata di blocco e le schermate di sistema che si nascondono all'accessibilità non ricevono input. Le app che nascondono il proprio schermo compaiono nere.
- Un telefono non ha un puntatore che passa sopra gli elementi, quindi il mouse si muove solo mentre il suo pulsante è premuto. La tastiera digita testo, non tasti.
- I file non passano per gli appunti di un telefono che è il computer remoto: Android non ha lì un elenco di file. Usare i pulsanti
  dei file.

**Ovunque**

- L'audio occupa circa 128 kbit/s mentre qualcosa viene riprodotto, il microfono circa 32 kbit/s. Il silenzio non viene inviato.
- Gli appunti trasportano testo, immagini (PNG, fino a 16 MB) e file.
- Wake-on-LAN richiede un altro computer della stessa rete con il programma in esecuzione, e Wake-on-LAN attivato per la scheda di rete
  del computer da riattivare.
- La cartella di ricezione e **Salva qui** con una cartella funzionano solo in Chrome ed Edge su un computer. Altrove i file arrivano come
  download, uno per uno.
- L'etichetta vicino al puntatore, e il rilascio su una cartella sotto di esso, richiedono un computer remoto con Windows.

**Il pannello dei file: elenchi, nomi e trasferimenti**

- Ogni risposta di un elenco ha al massimo 500 voci, e meno quando i nomi sono lunghi: i nomi di una risposta occupano al massimo circa 128 KiB. Il visualizzatore
  chiede la parte successiva finché la risposta non dice che non ce ne sono altre.
- Una cartella con più di 50 000 voci non viene elencata. Un elenco che richiede più di 5 secondi si interrompe.
- Un visualizzatore può avere 4 richieste di elenco nel pannello nello stesso momento, e tutti i visualizzatori insieme 32. Il programma risponde alle altre con una
  risposta di occupato, e il pannello dice **Il computer remoto è occupato. Riprovare tra un momento.**
- Un percorso ha al massimo 4096 caratteri e al massimo 64 parti. Un nome ha al massimo 255 caratteri. In un percorso c'è `/` tra le parti.
  Su Windows inizia con una lettera di unità, come `C:/`. Un nome con `<>:"|?*`, un nome che termina con un punto o uno spazio e un
  nome di dispositivo (come `CON` o `NUL`) non sono nomi di file per il pannello.
- Un nome con un carattere di controllo o un indicatore di direzione, e un nome di più di 255 caratteri, compare con il segno � al posto
  di ciascuno di tali caratteri. Il pannello non può aprire quel file o quella cartella.
- Una cartella prelevata dal pannello, e i file di un incolla dal computer remoto, hanno al massimo 100 000 file, e nessun limite di byte: il disco del proprio dispositivo
  dice quando è pieno. Una cartella con più file viene rifiutata, e un incolla di più file invia i primi 100 000. Il pannello non preleva un intero disco. Un gruppo di
  file va in un solo trasferimento, e un secondo trasferimento non può iniziare finché il primo non termina.
- Una nuova cartella viene creata con un nome libero. Se il nome è occupato, il pannello lo dice e non crea nulla.
- Il pannello parte con i dischi e le scorciatoie (Desktop, Download, Documenti, Immagini) dell'utente alla console.

**I metodi**

- Il metodo ② funziona raramente con i dati mobili, perché l'operatore non dà al telefono un indirizzo pubblico.
- Il metodo ③ funziona solo con IPv4, come AdHoc Relay. Il computer remoto non deve andare in stop (vedere [Tramite AdHoc Relay](#way-3)). Con
  una porta dinamica, il codice cambia a ogni avvio del programma: solo una porta fissa lo mantiene attraverso un riavvio.
- Il metodo ④ con un solo codice funziona solo con IPv4 e TCP, sulla porta di `--listen`. Se il programma chiede al router tramite UPnP, il router
  può dare una porta diversa all'esterno, e il codice mostra quella porta.
- Il metodo ④ con due codici richiede una nuova coppia di codici per ogni visualizzatore e dopo ogni interruzione. Non ha un relay (TURN), quindi questi casi
  richiedono il metodo ③:
  - due NAT simmetrici,
  - un telefono in una rete mobile e un router che lascia entrare solo ciò che ha richiesto.

<a id="building"></a>

## Compilazione

GitHub compila tutto. Ogni esecuzione di [`build.yml`](../../.github/workflows/build.yml) produce:

- il programma per Windows, Linux e macOS, ciascuno con la sua libreria di cifratura accanto,
- il programma di installazione di ogni programma Windows, e il pacchetto `.deb` per Debian e Ubuntu,
- `THIRD_PARTY_NOTICES.md` e `SHA256SUMS.txt`, lo SHA-256 di ogni file della versione pubblicata,
- l'app Android (`android/`), con il programma come sua libreria, per le ABI arm64-v8a, armeabi-v7a e x86_64,
- la pagina.

Quando un push su `main` supera ogni compilazione, il workflow pubblica i risultati come release della versione in
`host/Cargo.toml` (`v1.0.0`). Una nuova versione ottiene una release propria. Quando la stessa versione viene compilata di nuovo, i nuovi file
sostituiscono i file della sua release.

Per compilare in locale:

```text
cd host
cargo build --release --locked     the program: host/target/release/adhoc-remotedesk

cd viewer
npm ci
npm run build                      the page: viewer/AdHocRemoteDesk.html, one file; viewer.html with viewer.js beside it
npm run pictures                   the pictures of this README: docs/*.svg
```

`--locked` e `npm ci` compilano con le versioni di `host/Cargo.lock` e `viewer/package-lock.json`, e falliscono quando un file di blocco non corrisponde al suo
manifesto. Per prendere versioni più nuove, eseguire `cargo update` in `host` o `npm update` in `viewer`. Poi eseguire `node packaging/notices.mjs` dalla radice del
repository, per rifare `THIRD_PARTY_NOTICES.md` e `third-party/`.

La compilazione del programma mette anche la libreria di cifratura accanto al programma. Prende il file della versione pubblicata di cui si fida `host/adhoc-crypto.lock`,
e controlla lo SHA-256 del file. Quando l'hash non è quello elencato, la compilazione si ferma e cancella il file. Per fidarsi di una versione più nuova di adhoc-crypto,
controllare il suo commit e i suoi file, mettere i suoi hash e il suo commit in `host/adhoc-crypto.lock` (l'intestazione di quel file dice come) e provare la
compilazione su ogni sistema. Tre variabili d'ambiente cambiano questo:

| Variabile | Che cosa fa |
|:--|:--|
| `ADHOC_CRYPTO=off` | La compilazione non scarica nessuna libreria: mettere la propria libreria accanto al programma |
| `ADHOC_CRYPTO_URL` | La compilazione scarica la libreria da questo indirizzo, per esempio dalla propria compilazione. Non controlla il file, a meno che `ADHOC_CRYPTO_SHA256` dia l'hash |
| `ADHOC_CRYPTO_SHA256` | L'hash di 64 cifre esadecimali che il file deve avere, al posto dell'hash di `host/adhoc-crypto.lock` |

Su Linux, installare queste librerie prima di compilare il programma:

```text
sudo apt-get install pkg-config clang libclang-dev libpipewire-0.3-dev libspa-0.2-dev libpulse-dev nasm
```

<details>
<summary>L'app Android e la sua firma</summary>

Per compilare l'app Android servono l'[Android NDK](https://developer.android.com/ndk) e
[cargo-ndk](https://github.com/bbqsrc/cargo-ndk). La libreria di cifratura proviene dalla sua release e va accanto al programma,
con il nome che l'app carica. Lo script `packaging/adhoc-crypto.sh` prende il file dalla release di cui si fida `host/adhoc-crypto.lock` e ne controlla lo SHA-256:

```text
cd host
cargo ndk -t arm64-v8a --platform 29 rustc --lib --release --crate-type cdylib
cp target/aarch64-linux-android/release/libadhoc_remotedesk.so ../android/src/main/jniLibs/arm64-v8a/
sh ../packaging/adhoc-crypto.sh fetch adhoc-crypto-android-arm64.so ../android/src/main/jniLibs/arm64-v8a/libadhoc-crypto-0.1.so

cd android
gradle assembleRelease             the app: android/build/outputs/apk/release/
```

Il workflow firma l'APK di release con la chiave dei secret del repository: `ANDROID_KEYSTORE`, `ANDROID_KEYSTORE_PASSWORD`
e `ANDROID_KEY_ALIAS`. Di conseguenza, una nuova versione si installa sopra la precedente. Senza questi secret, una chiave di debug firma
l'APK.

</details>

Dopo aver modificato la tabella dei tasti (`keymap/dom_code_data.inc`), eseguire `node keymap/gen.mjs`.

<details>
<summary>Le cartelle e i file</summary>

- [`RemoteDesk.cs`](../../RemoteDesk.cs): la descrizione del protocollo che usano il programma e la pagina.
- [`host/`](../../host): il programma, in Rust.
  - `src/relay.rs`: il metodo ③, il codice del relay e ciò che il programma fa con una connessione dopo l'incontro. L'incontro stesso è
    nel runtime di AdHoc, in `protocol/lib/network/TCP/relay.rs`.
  - `src/portmap.rs`: il metodo ④, la porta del router, tramite UPnP, NAT-PMP e PCP.
  - `src/direct.rs`: il metodo ④, WebRTC con [str0m](https://github.com/algesten/str0m).
- [`viewer/`](../../viewer): la pagina, in TypeScript.
  - `src/direct.ts`: il metodo ④.
  - `src/scene.ts`: l'immagine della pagina, in uno stile disegnato a mano realizzato con [Rough.js](https://roughjs.com), con testo nel
    carattere [Coming Soon](https://fonts.google.com/specimen/Coming+Soon).
- [`android/`](../../android): l'app per telefono, in Kotlin. Acquisisce lo schermo e l'audio con MediaProjection, controlla il telefono
  tramite il suo servizio di accessibilità (`ControlService.kt`) e disegna i segni sopra le altre app. Il programma è la libreria dell'app,
  `libadhoc_remotedesk.so`, compilata da `host/` (`src/android/`).
- [`keymap/`](../../keymap): la tabella dei tasti della tastiera.
- [`docs/`](../../docs): le immagini di questo README. `npm run pictures` le disegna dal codice stesso della pagina, quindi mostrano la pagina
  com'è e si muovono da sole, come la pagina.

</details>

<a id="generate"></a>

<details>
<summary>Generare di nuovo il codice del protocollo</summary>

Dopo aver modificato `RemoteDesk.cs`, generare di nuovo il codice del protocollo con AdHocAgent:

```text
AdHocAgent RemoteDesk.cs generated
```

AdHocAgent mette il codice in `host/protocol` e `viewer/protocol` secondo i percorsi in `generated/RemoteDesk.md`. In una copia nuova
del repository, quel file non ha ancora percorsi. Per aggiungerli:

1. Alla fine della riga `Machine`, aggiungere `[](/<folder of the repository>/host/protocol/)`.
2. Alla fine della riga `Viewer`, aggiungere `[](/<folder of the repository>/viewer/protocol/)`.
3. Nello stesso file, attivare il passaggio rustfmt: cambiare il suo `regexp-off` in `regexp`.
4. Eseguire AdHocAgent su `RemoteDesk.md`.

La cartella `generated/` resta fuori dal repository, perché i suoi percorsi appartengono a un solo computer.

</details>

<details>
<summary>Video, audio e il Web Worker</summary>

Video e audio usano codice scritto a mano, non i pack generati, in modo che un fotogramma o un pacchetto non allochi memoria:

- `Machine.VideoPacket` su entrambi i lati: `Frame` in `host/src/video.rs` e in `viewer/src/worker/video.ts`.
- `AudioPacket` nella pagina: `Sound` in `viewer/src/worker/sound.ts`.

Il codec e la velocità del video seguono i visualizzatori:

- `Viewer.Hello.codecs` elenca i codec che la pagina decodifica. Per ogni schermo, `host/src/video.rs` prende il migliore dei codec che
  i codificatori della piattaforma (`codecs()` in `host/src/<platform>/video.rs`) e tutti i suoi visualizzatori hanno. `Machine.VideoFormat.codec`
  dice alla pagina quale ottiene.
- `Congestion` in `host/src/video.rs` imposta il bitrate in base ai tempi di andata e ritorno che i visualizzatori comunicano. `Viewer.VideoControl.max_kbps`
  è il limite che il pulsante **Dati** imposta.

`RemoteDesk.cs` elenca questi pack dopo `--` nei commenti degli host. Il programma indica il loro tipo nel blocco `_allocator`
di `host/protocol/gen/machine.rs`, e un blocco modificato resta quando AdHocAgent genera di nuovo il codice.

La connessione della pagina viene eseguita in un Web Worker (`viewer/src/worker/`). La pagina stessa gestisce lo schermo, i pulsanti e l'input
(`viewer/src/*.ts`). `npm run build` mette entrambi in `viewer.js`, e poi mette `viewer.js` in `AdHocRemoteDesk.html`.

</details>

<a id="license"></a>

## Licenza

AdHoc RemoteDesk è concesso in licenza con la [PolyForm Shield License 1.0.0](../../LICENSE).

Lo si può usare, modificare e dare ad altri per qualsiasi scopo, tranne per fornire un prodotto che gli faccia concorrenza. La concorrenza si giudica dalla funzione: un prodotto che fa lo stesso lavoro è concorrente, anche se è gratuito.

La libreria di esecuzione del protocollo in `host/protocol/lib` e `viewer/protocol/lib` ha la stessa licenza. Il codice che AdHoc ha generato (le cartelle `gen`) non ha alcuna restrizione. Le parti di terze parti mantengono le proprie licenze.

Il software di terze parti nel programma, nella pagina e nell'app, e le sue licenze: [THIRD_PARTY_NOTICES.md](../../THIRD_PARTY_NOTICES.md).
