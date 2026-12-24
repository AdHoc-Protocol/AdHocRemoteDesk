# AdHoc RemoteDesk

<p align="center">
<a href="../../README.md">English</a> ·
<a href="README.zh-CN.md">简体中文</a> ·
<a href="README.zh-TW.md">繁體中文</a> ·
<a href="README.ja.md">日本語</a> ·
<a href="README.ko.md">한국어</a> ·
<a href="README.de.md">Deutsch</a> ·
<b>Français</b> ·
<a href="README.es.md">Español</a> ·
<a href="README.pt.md">Português</a> ·
<a href="README.it.md">Italiano</a>
</p>

Voyez et contrôlez un ordinateur ou un téléphone depuis un navigateur. L’ordinateur distant peut fonctionner sous Windows, Linux, macOS ou Android. Vous n’installez
rien de votre côté : la page s’exécute dans Chrome ou Edge, sur un ordinateur, une tablette ou un téléphone. La connexion est chiffrée de bout en bout.

AdHoc RemoteDesk est votre propre TeamViewer ou AnyDesk. Il rend la même aide à distance, mais aucune société ne se place au milieu.
L’ordinateur distant exécute un seul programme (un téléphone exécute une seule application), et vous ouvrez une seule page. La page et le programme se trouvent
d’eux-mêmes : dans un seul réseau, par Internet, par un relais à vous, ou directement.

| | TeamViewer, AnyDesk et leurs semblables | AdHoc RemoteDesk |
|:--|:--|:--|
| Qui vous connecte | les serveurs de la société, avec l’ID de l’appareil | personne : la page et le programme se rejoignent directement, ou par un relais que vous gérez |
| Ce qu’il faut pour se connecter | un ID et un mot de passe de leur service | le code de connexion que le programme affiche, avec le jeton dedans |
| Sur votre appareil | leur application | une page dans Chrome ou Edge, sur un ordinateur ou un téléphone : un seul fichier, `AdHocRemoteDesk.html` |

Sur l’image, votre appareil et l’ordinateur distant sont chacun derrière un routeur. L’écran, le son, le presse-papiers et les fichiers
viennent à vous, et votre clavier, votre souris, votre écran tactile et votre microphone vont à l’ordinateur distant.

![Vous voyez et contrôlez l’ordinateur distant depuis un navigateur, par Internet](../overview.svg)

> [!IMPORTANT]
> **AdHoc RemoteDesk est construit avec [AdHoc](https://github.com/AdHoc-Protocol/AdHoc-protocol), un générateur de code réseau.
> Sans AdHoc, ce projet n’existerait pas.**
>
> Un fichier C# d’environ 780 lignes, [`RemoteDesk.cs`](../../RemoteDesk.cs) à la racine du dépôt, décrit toute la couche
> réseau. À partir de ce fichier, AdHoc génère environ 79 000 lignes de code réseau en Rust et en TypeScript.
>
> **Chacun peut étendre le protocole et ajouter n’importe quelle fonction en cinq minutes environ.** Voir [Construit avec AdHoc](#built-with-adhoc).

## Ce que le programme fait

- **Voir et contrôler.** Vous voyez l’écran et vous utilisez le clavier, la souris et le toucher avec jusqu’à dix doigts. Vous voyez un grand
  écran pixel par pixel, ou vous le zoomez avec deux doigts.
- **Le son dans les deux sens.** Votre appareil joue le son de l’ordinateur distant, et les haut-parleurs de l’ordinateur distant jouent votre microphone.
  Le son est compressé (Opus) : il est donc clair aussi par Internet.
- **Le presse-papiers dans les deux sens.** Copiez du texte, une image ou des fichiers d’un côté et collez-les de l’autre.
- **Les fichiers dans les deux sens.** Envoyez des fichiers à l’ordinateur distant, ou laissez l’utilisateur distant choisir un fichier pour vous.
- **Personne n’est nécessaire là-bas.** Le programme peut démarrer avec Windows comme service. Vous vous connectez alors après un redémarrage, à l’écran
  de connexion et dans les invites de Windows (UAC), sans personne devant l’ordinateur distant.
- **Redémarrer et réveiller.** Redémarrez l’ordinateur distant depuis la page, et reconnectez-vous à son retour. Réveillez un ordinateur en veille
  par un autre ordinateur de son réseau (Wake-on-LAN).
- **Confidentialité.** L’écran de l’ordinateur distant devient noir pour les personnes qui sont devant lui, et sa propre souris et son propre clavier ne font rien, pendant que
  vous travaillez (Windows).
- **L’utilisateur distant décide.** L’utilisateur distant choisit ce que les observateurs peuvent faire : contrôle, presse-papiers, fichiers, son, microphone,
  confidentialité, redémarrage.
- **Dessiner sur l’écran.** Montrez à l’utilisateur distant où appuyer, au lieu de l’expliquer. Vos traits, cercles et flèches s’effacent
  d’eux-mêmes.
- **Plusieurs à la fois.** Jusqu’à 8 observateurs peuvent se connecter à un ordinateur, et l’un d’eux le contrôle. Une page contient plusieurs
  ordinateurs : en onglets, en mosaïque, flottants, ou chacun dans sa propre fenêtre.
- **Les téléphones, dans les deux sens.** Un téléphone Android est un ordinateur distant comme un autre. Vous le voyez et vous le contrôlez, avec ses boutons Retour, Accueil
  et Applications récentes. Un téléphone peut aussi être votre appareil : la page dans son navigateur contrôle un ordinateur. Une rangée de touches donne les
  touches qu’un téléphone n’a pas (Ctrl, Alt, Win, Esc, F1-F12).
- **Aucune société au milieu.** La page et le programme se rejoignent directement, ou par un relais que vous gérez. Toutes les données entre eux sont
  chiffrées ([Noise](https://noiseprotocol.org/)), et seul celui qui a le jeton entre.
- **Le code de connexion par la caméra.** Le programme affiche aussi son code de connexion sous forme de QR code. La page, sur un téléphone, lit le code avec la caméra
  et conserve l’ordinateur sous un nom que vous lui donnez. La fois suivante, un appui suffit pour se reconnecter.
- **Un relais pour d’autres serveurs aussi.** Avec la méthode ③, le relais peut mener à Bureau à distance de Windows, à SSH ou à n’importe quel autre port, au lieu de
  AdHoc RemoteDesk. Vous vous connectez alors avec le programme propre à chaque serveur.

<a id="built-with-adhoc"></a>

## Construit avec AdHoc

AdHoc RemoteDesk existe grâce à [AdHoc](https://github.com/AdHoc-Protocol/AdHoc-protocol). AdHoc est un générateur de code
pour les protocoles binaires. Vous décrivez la couche réseau de tout un système dans un seul fichier C#. Ensuite, AdHoc génère le code réseau
dans les langages que vous choisissez.

AdHoc RemoteDesk a un seul fichier de ce genre, [`RemoteDesk.cs`](../../RemoteDesk.cs). Il décrit le programme, la page, chaque message entre
eux et l’ordre de la session. À partir de ce fichier, AdHoc génère :

- le code réseau du programme en Rust (l’application Android utilise le même code),
- le code réseau de la page en TypeScript,
- les messages binaires, petits sur le réseau et identiques octet pour octet des deux côtés,
- le chiffrement : la poignée de main Noise XX, la vérification de la clé et le jeton,
- le transport : WebSocket, TCP, et la mise en relation sur AdHoc Relay.

**Lisez la description du protocole : [`RemoteDesk.cs`](../../RemoteDesk.cs).** Elle se trouve à la racine du dépôt. Ses
commentaires expliquent chaque partie : vous pouvez donc la lire même si vous ne connaissez pas AdHoc.

**Comparez-la ensuite avec le code généré.** Ouvrez la description et le code généré côte à côte. Chaque pack de la
description devient une struct en Rust et une classe en TypeScript, avec les mêmes champs et les mêmes commentaires :

| Dans `RemoteDesk.cs` | En Rust, pour le programme | En TypeScript, pour la page |
|:--|:--|:--|
| Le pack `Viewer.Hello`, la connexion | [`viewer_hello.rs`](../../host/protocol/gen/__/viewer_hello.rs) | [`Viewer_Hello.ts`](../../viewer/protocol/gen/__/Viewer_Hello.ts) |
| Tous les packs | [`host/protocol/gen/__/`](../../host/protocol/gen/__/) | [`viewer/protocol/gen/__/`](../../viewer/protocol/gen/__/) |
| La connexion `Session` et ses états | [`host/protocol/gen/session/`](../../host/protocol/gen/session/) | [`viewer/protocol/gen/Session/`](../../viewer/protocol/gen/Session/) |
| L’environnement d’exécution d’AdHoc : sockets, WebSocket, Noise, le relais | [`host/protocol/lib/`](../../host/protocol/lib/), [`host/src/lib_extra/`](../../host/src/lib_extra/) | [`viewer/protocol/lib/`](../../viewer/protocol/lib/) |

| Partie | Lignes | Qui l’écrit |
|:--|--:|:--|
| `RemoteDesk.cs`, la description de la couche réseau, avec ses commentaires | environ 780 | une personne |
| Le code réseau en Rust et en TypeScript | environ 79 000 | AdHoc |
| L’écran, le son, la saisie et la page | environ 25 000 | une personne |

Sans AdHoc, une personne écrit deux fois le code réseau, en Rust et en TypeScript. Ensuite, elle garde les deux en phase à chaque
modification, car un seul octet faux casse la connexion. Avec AdHoc, une modification est de quelques lignes dans la description, et AdHoc
génère de nouveau le code des deux côtés.

### Ajouter une fonction en cinq minutes

Chacun peut étendre le protocole et ajouter la fonction dont il a besoin, en cinq minutes environ. Vous n’écrivez aucun code réseau à la main.
Par exemple, voici toutes les étapes pour que la page envoie une courte note au programme :

1. **Dans [`RemoteDesk.cs`](../../RemoteDesk.cs)**, ajoutez une classe pour le message du côté qui l’envoie. La page envoie la note,
   donc la classe va dans `Viewer` :

   ```csharp
   public class Note { [D(+256)] string text; }
   ```

2. **Dans le même fichier**, ajoutez le nom `Viewer.Note` à la liste de l’état de session `Working`. La page peut alors envoyer le
   message tant que la session est ouverte.
3. **Générez de nouveau le code** avec AdHocAgent : voir [Générer de nouveau le code du protocole](#generate). AdHoc écrit le nouveau code
   pour les deux côtés.
4. **Envoyez le message d’un côté, et recevez-le de l’autre.** La page appelle `send_Viewer_Note`. Le programme ajoute son
   gestionnaire à `on_receive_d::Viewer_Note`.

Le message circule en binaire et chiffré, et les deux côtés vérifient sa taille (256 caractères au plus dans `text`).

**Construisez-vous un programme en réseau à vous ?** Décrivez sa couche réseau dans un seul fichier, et laissez
[AdHoc](https://github.com/AdHoc-Protocol/AdHoc-protocol) écrire le code.

## Sommaire

| Section | Ce qu’elle contient |
|:--|:--|
| [Démarrage rapide](#quick-start) | Télécharger et installer.<br>Contrôler un ordinateur, un téléphone, ou depuis un téléphone |
| [Le premier démarrage](#the-first-start) | Ce que l’utilisateur distant autorise au premier démarrage, sur chaque système |
| [Paramètres du programme](#settings-of-the-program) | Ce que les observateurs peuvent faire.<br>Démarrer avec Windows : se connecter sans personne sur place |
| [Comment se connecter](#how-to-connect) | Quelle méthode est la vôtre.<br>Chaque méthode pas à pas, avec des images |
| [Quand vous vous connectez](#when-you-connect) | Le chiffrement, la clé, le jeton |
| [Vos ordinateurs](#your-computers) | Le téléphone lit le QR code du code de connexion.<br>La page garde les ordinateurs par nom : un appui connecte |
| [Dans une session](#in-a-session) | La barre, le dessin, plusieurs observateurs, plusieurs ordinateurs |
| [Android](#android) | Un téléphone comme ordinateur distant, ce qu’il faut y autoriser, un téléphone comme votre appareil |
| [Options du programme](#program-options) | Les options pour une console, un script ou un service |
| [Sécurité](#safety) | Qui peut entrer, et ce qui est conservé où |
| [En cas de problème](#when-something-goes-wrong) | Ce que disent la page et le programme, et que faire |
| [Limites](#limits) | Ce qui ne fonctionne pas, et où |
| [Compilation](#building) | Pour les développeurs |
| [Licence](#license) | La licence du produit |

<a id="quick-start"></a>

## Démarrage rapide

<a id="download"></a>

### Télécharger

Téléchargez les fichiers dont vous avez besoin depuis la [dernière version](https://github.com/AdHoc-Protocol/AdHocRemoteDesk/releases/latest) :

| Pour | Fichier |
|:--|:--|
| L’ordinateur distant sous Windows | [`adhoc-remotedesk-windows-x64.zip`](https://github.com/AdHoc-Protocol/AdHocRemoteDesk/releases/latest/download/adhoc-remotedesk-windows-x64.zip) |
| L’ordinateur distant sous Windows 32 bits | [`adhoc-remotedesk-windows-x86.zip`](https://github.com/AdHoc-Protocol/AdHocRemoteDesk/releases/latest/download/adhoc-remotedesk-windows-x86.zip) |
| L’ordinateur distant sous Windows sur ARM | [`adhoc-remotedesk-windows-arm64.zip`](https://github.com/AdHoc-Protocol/AdHocRemoteDesk/releases/latest/download/adhoc-remotedesk-windows-arm64.zip) |
| L’ordinateur distant sous Linux | [`adhoc-remotedesk-linux-x64.tar.gz`](https://github.com/AdHoc-Protocol/AdHocRemoteDesk/releases/latest/download/adhoc-remotedesk-linux-x64.tar.gz) |
| L’ordinateur distant sous macOS, Apple silicon | [`adhoc-remotedesk-macos-arm64.tar.gz`](https://github.com/AdHoc-Protocol/AdHocRemoteDesk/releases/latest/download/adhoc-remotedesk-macos-arm64.tar.gz) |
| L’ordinateur distant sous macOS, Intel | [`adhoc-remotedesk-macos-x64.tar.gz`](https://github.com/AdHoc-Protocol/AdHocRemoteDesk/releases/latest/download/adhoc-remotedesk-macos-x64.tar.gz) |
| Le téléphone ou la tablette distants sous Android 10 ou ultérieur | [`AdHocRemoteDesk.apk`](https://github.com/AdHoc-Protocol/AdHocRemoteDesk/releases/latest/download/AdHocRemoteDesk.apk) |
| Votre appareil : un ordinateur, une tablette, un téléphone | [`AdHocRemoteDesk.html`](https://github.com/AdHoc-Protocol/AdHocRemoteDesk/releases/latest/download/AdHocRemoteDesk.html) : la page, en un seul fichier |

Décompressez le programme dans un dossier à lui. La bibliothèque de chiffrement placée à côté du programme fait partie du programme : ne
la déplacez donc pas. La version publiée contient aussi `SHA256SUMS.txt`, avec le SHA-256 de chaque fichier, pour vérifier un
téléchargement. Vous pouvez aussi compiler vous-même tous les fichiers, voir [Compilation](#building).

Vous avez besoin seulement de Bureau à distance de Windows, de SSH ou d’un autre port par un relais, sans AdHoc RemoteDesk ? Alors les petits scripts
[AdHoc Relay](https://github.com/AdHoc-Protocol/AdHocRelay#any-port-of-the-server) le font seuls, et vous n’installez
rien d’autre. Le programme `adhoc-remotedesk` sait le faire aussi : voir [Le relais pour d’autres serveurs](#relay).

<a id="macos-not-opened"></a>
Sous macOS, `adhoc-remotedesk` téléchargé avec un navigateur ne démarre pas par un double-clic : macOS affiche **« adhoc-remotedesk » n’a pas été ouvert : Apple n’a pas pu vérifier que « adhoc-remotedesk » ne contient pas de logiciel malveillant** (en anglais : **"adhoc-remotedesk" Not Opened: Apple could not verify "adhoc-remotedesk" is free of malware**).

<details>
<summary>macOS : comment démarrer le programme</summary>

Le navigateur marque chaque fichier qu’il télécharge. macOS n’ouvre un programme marqué que si le programme est signé avec un Apple
Developer ID. Or `adhoc-remotedesk` n’est pas signé.

Le plus simple est de télécharger le programme avec Terminal, et non avec un navigateur. `curl` ne marque pas ce qu’il télécharge : macOS
n’arrête donc pas le programme. Une seule ligne télécharge le programme, le décompresse et le démarre :

- Apple silicon (M1, M2 et suivants) :

  ```bash
  mkdir -p ~/adhoc-remotedesk && cd ~/adhoc-remotedesk && curl -L https://github.com/AdHoc-Protocol/AdHocRemoteDesk/releases/latest/download/adhoc-remotedesk-macos-arm64.tar.gz | tar -xz && ./adhoc-remotedesk
  ```

- Intel :

  ```bash
  mkdir -p ~/adhoc-remotedesk && cd ~/adhoc-remotedesk && curl -L https://github.com/AdHoc-Protocol/AdHocRemoteDesk/releases/latest/download/adhoc-remotedesk-macos-x64.tar.gz | tar -xz && ./adhoc-remotedesk
  ```

Pour démarrer le programme la fois suivante, saisissez `~/adhoc-remotedesk/adhoc-remotedesk` dans Terminal. Ou double-cliquez sur `adhoc-remotedesk` dans
le dossier `adhoc-remotedesk` de votre dossier personnel. La même ligne, de nouveau, met le programme à jour vers la dernière version.

Si vous avez déjà téléchargé le programme avec un navigateur, appuyez sur **Terminé** (**Done**) dans le message. Utilisez ensuite l’une de ces méthodes :

- Retirez la marque du dossier du programme. Cela retire la marque du programme et de sa bibliothèque en une seule fois. Dans Terminal, saisissez
  `xattr -dr com.apple.quarantine ` avec une espace à la fin, faites glisser le dossier du programme dans la fenêtre et appuyez sur **Return** :

  ```bash
  xattr -dr com.apple.quarantine ~/Downloads/adhoc-remotedesk-macos-arm64
  ```

- Ou, sans Terminal, ouvrez Réglages Système > Confidentialité et sécurité (System Settings > Privacy & Security). En bas, à **« adhoc-remotedesk » a été bloqué**
  (**"adhoc-remotedesk" was blocked**), appuyez sur
  **Ouvrir quand même** (**Open Anyway**) et saisissez votre mot de passe. macOS peut ensuite arrêter la bibliothèque de chiffrement de la même manière : faites la même chose une
  deuxième fois pour la bibliothèque.

❌ Sur les versions récentes de macOS, un clic droit puis **Ouvrir** ne laisse plus passer un programme.

</details>

### Installer

Les fichiers de [Télécharger](#download) s’exécutent tels quels : un installateur n’est donc pas nécessaire. Chaque système a aussi un installateur ou un script
qui met le programme en place et le démarre avec votre session. Leurs sources sont dans le dossier [`packaging`](../../packaging).

**Windows.** Téléchargez `adhoc-remotedesk-windows-x64-setup.exe` et exécutez-le en tant qu’administrateur. Pour Windows 32 bits, utilisez
`adhoc-remotedesk-windows-x86-setup.exe`. Pour Windows sur ARM, utilisez `adhoc-remotedesk-windows-arm64-setup.exe`. L’installateur n’est
pas signé : SmartScreen peut donc afficher **Windows a protégé votre ordinateur** (**Windows protected your PC**). Appuyez sur **Informations complémentaires** (**More info**), puis sur **Exécuter quand même** (**Run anyway**). L’installateur :

- copie le programme et sa bibliothèque dans `C:\Program Files\AdHoc RemoteDesk` et ajoute une entrée au menu Démarrer. L’entrée demande
  les droits d’administrateur à chaque démarrage, car le programme garde sa clé à côté de lui ;
- ajoute une règle du Pare-feu Windows pour les ports TCP et UDP `8765` sur les réseaux privés et de domaine. Windows ne pose la question du pare-feu que lorsqu’un
  utilisateur démarre le programme. Un service ne reçoit aucune question : il a donc besoin de la règle ;
- sur demande, crée le service ([Démarrer avec Windows](#start-with-windows)).

Le désinstallateur retire le programme, le service et la règle. Il garde la clé et les réglages. Appuyez sur **Oui** quand il demande
s’il faut les supprimer aussi. Pour changer le port de la règle, exécutez `firewall.ps1` depuis le dossier du programme en tant qu’administrateur,
par exemple `powershell -ExecutionPolicy Bypass -File firewall.ps1 -Action Add -Port 9000`.

Pour une installation ou une désinstallation silencieuse, utilisez ces options. `/TASKS` nomme les tâches à exécuter : `firewall`, `service`, `elevate`,
`desktopicon`.

```text
adhoc-remotedesk-windows-x64-setup.exe /VERYSILENT /SUPPRESSMSGBOXES /NORESTART /TASKS="firewall,service"
"C:\Program Files\AdHoc RemoteDesk\unins000.exe" /VERYSILENT /SUPPRESSMSGBOXES /NORESTART /PURGE
```

`/PURGE` supprime aussi la clé et les réglages. N’utilisez pas `/DIR` : le service s’exécute toujours depuis
`C:\Program Files\AdHoc RemoteDesk`.

**Linux.** Sous Debian et Ubuntu, téléchargez `adhoc-remotedesk-linux-x64.deb` et installez-le. Démarrez ensuite le programme, ou activez
son service :

```bash
sudo apt install ./adhoc-remotedesk-linux-x64.deb
adhoc-remotedesk
systemctl --user enable --now adhoc-remotedesk
```

Le service est un service de l’utilisateur, non du système. Il démarre avec votre session graphique, car le programme capture l’écran et la saisie de cette
session. Un service du système n’a pas de session et ne peut pas le faire. Sur un ordinateur où personne n’est assis,
activez la connexion automatique du bureau. Le code de connexion à communiquer se trouve dans `journalctl --user -u adhoc-remotedesk`. Mettez les
[options](#program-options) dans `~/.config/adhoc-remotedesk/options`, sur une seule ligne, comme
`ADHOC_OPTIONS=--relay Tr7kQ2xZp4Lm9sWd>router.example.org:40000>`. Le programme garde sa clé et ses réglages dans
`~/.local/share/adhoc-remotedesk`. Pour les autres distributions, décompressez `adhoc-remotedesk-linux-x64.tar.gz` et exécutez `./install.sh`
dans son dossier. Il installe pour vous, ou pour tous les utilisateurs avec `sudo`. Il n’active le service qu’avec `--enable`.

**macOS.** Décompressez `adhoc-remotedesk-macos-arm64.tar.gz` (ou `-x64`, pour Intel) et exécutez `./install.sh` dans son dossier. Il
place le programme dans `~/Library/Application Support/AdHoc RemoteDesk` et ajoute un agent qui démarre à l’ouverture de session. Il ne démarre l’agent
qu’avec `--enable`. Le premier démarrage demande les autorisations de
[Le premier démarrage](#the-first-start) : **Enregistrement de l’écran** (**Screen Recording**) et **Accessibilité** (**Accessibility**).

### Contrôler un ordinateur

Ces étapes vous connectent quand l’ordinateur distant et votre appareil sont dans un même domicile ou un même bureau.

1. **Sur l’ordinateur distant**, double-cliquez sur `adhoc-remotedesk` (`adhoc-remotedesk.exe` sous Windows). Le programme ouvre sa fenêtre
   et demande comment vous vous connecterez.
2. **Sur l’ordinateur distant**, appuyez sur le numéro de la méthode : **1** pour un seul domicile ou bureau. La touche seule est la réponse : n’appuyez donc pas
   sur **Enter** ensuite.

   ```text
    🧭 How will the viewer reach this computer?

       1  🏠  From this network   the same home or office
       2  🌍  From the internet   this computer or its router has a public address
       3  🤝  Relay               AdHoc Relay on a router of yours
       4  ⚡  Direct              nothing to set up

    Press 1, 2, 3 or 4 › 1  🏠 From this network
   ```

   Le programme affiche le code de connexion dans un cadre et le met dans le presse-papiers. Le code de connexion contient tout ce dont la page a besoin : l’adresse, le
   port et, après `/`, le jeton.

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

3. **Sur l’ordinateur distant**, collez le code de connexion dans un message et envoyez-le à celui qui se connecte.
4. **Sur votre appareil**, ouvrez `AdHocRemoteDesk.html` dans Chrome ou Edge.
5. **Sur votre appareil**, appuyez sur le numéro sur lequel l’ordinateur distant a appuyé, ici **1**.
6. **Sur votre appareil**, collez le code de connexion, tel qu’il est arrivé, dans le champ sur la flèche venant de l’ordinateur distant. Ce champ porte
   l’étiquette **Son code vous parvient : collez-le ici**.

   La page se connecte aussitôt, et vous n’appuyez sur rien d’autre. Un code que vous saisissez à la main se connecte quand vous appuyez sur **Enter**.

Après que vous avez collé le code de connexion, la page ressemble à ceci :

![Méthode 1 sur la page : le code de connexion est collé, et la page joint l’ordinateur distant dans le même réseau](../page-1-ready.svg)

L’image montre ce qui se passe sur la méthode que vous avez choisie. Elle dessine votre ordinateur, l’ordinateur distant, leurs routeurs et ce qui se trouve
entre eux : une maison pour un seul réseau, ou un nuage pour Internet. Les couleurs montrent l’état de chaque partie :

- **Orange** : la page attend cette partie.
- **Bleu** : cette partie est en route, et une lumière parcourt son chemin.
- **Vert** : cette partie est faite, et des impulsions parcourent son chemin dans les deux sens.
- **Pâle** : cette partie est tombée en panne, et son impulsion s’arrête. Les mots à côté disent quoi vérifier.

Les méthodes ②, ③ et ④ de [Comment se connecter](#how-to-connect) montrent leurs propres images. Sur la page, sous l’image, **Ce qui se passe, en détail**
ouvre le journal de chaque étape : les adresses, les durées et les réponses des serveurs STUN.

❌ L’adresse seule ne suffit pas, car sans le jeton l’ordinateur distant ne laisse entrer personne. Envoyez le code de connexion entier, ou à la fois
l’adresse et le jeton.

La fenêtre du programme retient votre réponse : la fois suivante, **Enter** suffit. Avec la méthode ③, vous ne collez qu’une seule fois le code du relais : la
ligne unique que copie la page d’AdHoc Relay, par exemple `Tr7kQ2xZp4Lm9sWd👉router.example.org:40000👉`. Ensuite, le programme la
propose de nouveau. Le programme conserve ce qu’il retient dans `adhoc-remotedesk.settings`, à côté du programme. La fenêtre reste ouverte tant que
le programme s’exécute, et fermer la fenêtre arrête le programme.

C’est tout quand les deux sont dans un même domicile ou bureau. Depuis un autre réseau, voir [Comment se connecter](#how-to-connect), qui explique
les quatre méthodes.

### Contrôler un téléphone

1. **Sur le téléphone**, installez `AdHocRemoteDesk.apk` et ouvrez-le. Android demande une fois d’autoriser les applications de cette source.
2. **Sur le téléphone**, choisissez la méthode, comme sur un ordinateur, et appuyez sur **Show this screen**.
3. **Sur le téléphone**, dans la fenêtre d’Android, choisissez **l’écran entier**, puis appuyez sur **Start**.
4. **Sur le téléphone**, envoyez le code de connexion à celui qui se connecte. Le code de connexion est aussitôt dans le presse-papiers du téléphone, et **Share** sous le
   code le donne à une messagerie.
5. **Sur votre appareil**, ouvrez la page, appuyez sur le numéro de la méthode et collez le code de connexion. Vous voyez l’écran du téléphone.
6. **Sur le téléphone, une seule fois**, l’utilisateur distant autorise deux choses dans les paramètres du téléphone. Vous pouvez alors contrôler le téléphone et dessiner
   dessus. Voir [Ce qu’il faut autoriser sur le téléphone](#what-to-allow-on-the-phone).

### Contrôler depuis un téléphone

Ouvrez `AdHocRemoteDesk.html` dans Chrome sur votre téléphone ou votre tablette, et collez le code de connexion de l’ordinateur distant, comme sur un ordinateur.

Si vous êtes à côté de l’ordinateur distant, le téléphone peut lire le code de connexion avec sa caméra :

1. **Sur votre téléphone**, appuyez sur **📷 Scanner** à côté du champ du code de connexion.
2. **Sur votre téléphone**, pointez la caméra vers le QR code que le programme affiche sous son code de connexion.
3. **Sur votre téléphone**, la page demande **De quel ordinateur s’agit-il ?** : saisissez un nom. La page conserve l’ordinateur sous ce nom, voir
   [Vos ordinateurs](#your-computers).

Sur un téléphone, la barre s’adapte à l’écran étroit, vos doigts servent de toucher, et deux doigts zooment. Voir
[Un téléphone comme votre appareil](#a-phone-as-your-device).

<a id="the-first-start"></a>

## Le premier démarrage

Sur certains systèmes, l’utilisateur distant doit autoriser le partage d’écran au premier démarrage. Android le demande de nouveau à chaque démarrage :

| Système de l’ordinateur distant | Ce que fait l’utilisateur distant |
|:--|:--|
| Windows | Rien.<br>Quand Windows demande si `adhoc-remotedesk` peut recevoir des connexions, il l’autorise |
| Linux avec X11 | Rien |
| Linux avec Wayland | Autorise le partage de l’écran et de la saisie dans la boîte de dialogue du bureau.<br>Le programme retient la réponse |
| macOS | Active **Enregistrement de l’écran** (**Screen Recording**) et **Accessibilité** (**Accessibility**) pour le programme dans Réglages Système > Confidentialité et sécurité.<br>Puis redémarre le programme |
| Android | Autorise l’affichage de l’écran à chaque démarrage, car Android le demande à chaque fois.<br>Une seule fois : active le contrôle dans les paramètres d’accessibilité, et laisse l’application s’afficher par-dessus les autres applications pour les marques que vous dessinez |

<a id="settings-of-the-program"></a>

## Paramètres du programme

Dans la fenêtre du programme, à la première question, appuyez sur **5** pour les paramètres. Appuyez sur un numéro pour activer ou désactiver un élément, ou sur
**9** pour un nouveau jeton. Appuyez sur **Enter** pour revenir. Le programme conserve les paramètres et le jeton dans `adhoc-remotedesk.settings`,
à côté du programme.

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

**Ce que l’observateur peut faire (1-7).** Ce que l’utilisateur distant désactive (⛔), le programme le refuse, et la page ne le propose pas. Avec
**1** désactivé, vous ne faites qu’observer. Depuis une console ou un script, `--deny` fait la même chose (voir [Options du programme](#program-options)). Si le
service exécute le programme, il prend en compte un changement quand vous le désactivez puis le réactivez avec **8**.

**Browse (0)** (parcourir). Cet élément est désactivé au début. Quand il est activé, un observateur qui contrôle l’ordinateur peut utiliser le panneau de fichiers de la page :
il ouvre les disques et les dossiers de l’ordinateur, crée un dossier, en prend des fichiers et des dossiers, et choisit le dossier pour les
fichiers qu’il envoie. Browse ne fonctionne que si l’élément **3** est activé. Le programme lit et écrit avec les droits de l’utilisateur à la
console. Depuis une console ou un script, `--allow browse` fait la même chose.

**Change (m)** (modifier). Cet élément est désactivé au début. Quand il est activé, un observateur qui contrôle l’ordinateur peut aussi renommer, déplacer, copier et
supprimer les fichiers et les dossiers qu’il voit dans le panneau de fichiers. Change ne fonctionne que si **Browse** est activé, et le menu le dit quand ce
n’est pas le cas. Supprimer met l’élément dans la corbeille de l’utilisateur à la console et ne le supprime jamais définitivement. Depuis une console ou un
script, `--allow browse,modify` fait la même chose.

<a id="file-activity"></a>
**File activity (f)** (activité des fichiers). Le programme affiche une ligne pour chaque événement de fichier, en anglais dans toutes les langues : l’heure (heures, minutes, secondes), l’observateur, le chemin
complet, la taille et le résultat. Les événements sont : un dossier listé, un fichier reçu, un fichier envoyé, un dossier créé, un élément renommé,
déplacé, copié ou supprimé, un collage de fichiers, et chaque refus. Quand un observateur part, ou cesse de contrôler l’ordinateur, le
programme affiche le total de son activité sur les fichiers : combien de dossiers, de fichiers et d’octets, et combien de refus. Le programme garde les 5000
dernières lignes. Appuyez sur **f** dans ce menu, ou sur **F** pendant que le programme s’exécute, pour les afficher de nouveau. Un nom qu’un observateur a choisi est affiché
nettoyé : un caractère de contrôle, un caractère qui retourne le texte et un saut de ligne s’affichent comme un caractère de remplacement, de sorte qu’un
nom ne peut pas fabriquer une fausse ligne. Le programme écrit ces lignes dans sa fenêtre seulement. Le service de Windows n’a pas de fenêtre : les
lignes y sont donc perdues, et le programme n’en garde aucun fichier. Sous le service, le journal du service contient les autres informations.

<a id="start-with-windows"></a>
**Start with Windows (8)** (démarrer avec Windows), sous Windows seulement. Le programme devient un service de Windows. Alors :

- Il démarre avec Windows, avant que quiconque ouvre une session, et redémarre de lui-même s’il s’arrête.
- Vous voyez et contrôlez l’écran de connexion et les invites de Windows (UAC). **Ctrl+Alt+Del** dans le menu ⋯ fonctionne aussi.
- Il utilise le jeton que le programme conserve : le code de connexion reste donc le même d’un démarrage à l’autre.
- Vous pouvez redémarrer l’ordinateur distant depuis la page et vous reconnecter à son retour, sans personne sur place.

Pour l’activer :

1. **L’utilisateur distant** choisit d’abord la méthode (**1**, **2**, **3** ou **4**) et démarre le programme une fois. Le service le démarre
   ensuite avec cette méthode.
2. **L’utilisateur distant** appuie sur **5**, puis sur **8**, et confirme dans l’invite de Windows.
3. **Le programme** se copie dans `C:\Program Files\AdHoc RemoteDesk` et y crée le service. Il affiche le code de connexion et
   le met dans le presse-papiers.
4. **L’utilisateur distant** vous envoie le code de connexion une seule fois. Il reste le même après un redémarrage.

Pour le désactiver, appuyez sur **5**, puis de nouveau sur **8**. Le service écrit ce qu’il fait dans `adhoc-remotedesk-service.log`, dans
`C:\Program Files\AdHoc RemoteDesk`.

✅ Le code de connexion reste le même après un redémarrage avec la méthode ③ et un [port fixe](#way-3), avec la méthode ①, et avec la méthode ② quand l’adresse ne
change pas.

❌ La méthode ④ avec deux codes demande que quelqu’un, à l’ordinateur distant, colle le code de la page : elle ne fonctionne donc pas sans personne sur place.

<a id="new-token"></a>
**New token (9)** (nouveau jeton). Le programme crée son jeton au premier démarrage et le conserve : le jeton du code de connexion ne change donc pas. Appuyez sur
**9** quand les codes donnés avant ne doivent plus laisser entrer personne. Le programme crée un nouveau jeton, et il affiche le nouveau code de connexion à son
prochain démarrage. Si le service exécute le programme, désactivez puis réactivez le service avec **8**.

<a id="how-to-connect"></a>

## Comment se connecter

Il y a quatre méthodes pour se connecter. La méthode qui vous convient dépend de l’endroit où se trouvent l’ordinateur distant et votre appareil. Trouvez
votre cas dans ce tableau :

| Méthode | Quand l’utiliser | Ce qu’il faut configurer | Le code que vous collez sur la page |
|:--|:--|:--|:--|
| [1️⃣ Le même réseau](#way-1) | Les deux appareils sont dans un même domicile, un même bureau, ou sur un même Wi-Fi | Rien | `192.168.1.20:8765/K7QM2XHP9RTA4WZD8CNE-24NDRCK9` |
| [2️⃣ Depuis Internet](#way-2) | L’ordinateur distant a une adresse publique, ou son routeur redirige un port vers lui | Un port redirigé | `203.0.113.7:8765/K7QM2XHP9RTA4WZD8CNE-24NDRCK9` |
| [3️⃣ Par AdHoc Relay](#way-3) | Les deux appareils sont derrière un NAT, et personne ne peut rediriger un port | Un relais, une seule fois | `router.example.org:41933/K7QM2XHP9RTA4WZD8CNE-24NDRCK9` |
| [4️⃣ Direct](#way-4) | Les deux appareils sont derrière un NAT, et vous n’avez pas de relais | Rien | `203.0.113.7:8765/K7QM2XHP9RTA4WZD8CNE-24NDRCK9` quand le routeur de l’ordinateur distant ouvre un port.<br>Sinon `rd1a.…`, la réponse du programme au code de votre page |

Avec les méthodes ①-③, et avec la méthode ④ à un seul code, votre appareil appelle l’ordinateur distant. Avec la méthode ④ à deux codes, la page et le
programme se cherchent l’un l’autre.

Chaque méthode a besoin du jeton. Avec les méthodes ①-③, et avec la méthode ④ à un seul code, le jeton est dans le code de connexion, après `/`. Collez le code de connexion entier sur
la page, exactement comme le programme l’a affiché. Avec la méthode ④ à deux codes, c’est la réponse du programme qui porte le jeton.

L’application du téléphone propose les mêmes quatre méthodes, sous forme de tuiles. Les étapes sont les mêmes, mais sur le téléphone l’utilisateur distant appuie sur
**Show this screen** au lieu de démarrer le programme. L’application met le code de connexion dans le presse-papiers du téléphone, et **Share** l’envoie aussi.

✅ Vous voudrez peut-être vous connecter plus tard, des heures ou des jours après avoir reçu le code de connexion. L’ordinateur distant doit alors rester allumé, avec le programme
en cours d’exécution. Tant que le programme s’exécute, il empêche l’ordinateur de se mettre en veille de lui-même. L’écran peut s’éteindre, et cela n’arrête pas
le programme. Une mise en veille demandée à la main, ou un capot fermé, met quand même l’ordinateur en veille, et un ordinateur en veille ne laisse entrer personne :
[Wake-on-LAN](#your-computers) peut le réveiller.

<a id="way-1"></a>

### 1️⃣ Le même réseau

Utilisez cette méthode quand votre appareil et l’ordinateur distant sont dans le même réseau : un domicile, un bureau ou un Wi-Fi.

1. **L’utilisateur distant** démarre `adhoc-remotedesk` et appuie sur **1**. Le programme affiche le code de connexion de ce réseau et le met dans
   le presse-papiers, par exemple `192.168.1.20:8765/K7QM2XHP9RTA4WZD8CNE-24NDRCK9`.
2. **L’utilisateur distant** vous envoie le code de connexion. Le jeton est dedans.
3. **Vous** appuyez sur **1** sur la page et collez le code de connexion dans le champ sur sa flèche. La page se connecte.

Si l’ordinateur distant est dans plusieurs réseaux (un câble et le Wi-Fi, ou un VPN), le programme affiche son adresse dans l’un
d’eux. Pour trouver son adresse dans un autre réseau :

- **Windows** : exécutez `ipconfig` dans un terminal et trouvez la ligne `IPv4 Address` (en français, Adresse IPv4), par exemple `192.168.1.20`.
- **Linux** : exécutez `ip -4 addr` et trouvez la ligne `inet` du Wi-Fi ou du câble.
- **macOS** : ouvrez Réglages Système > Réseau > la connexion utilisée > Détails.

Si votre appareil est dans cet autre réseau, l’utilisateur distant met cette adresse dans le code de connexion, à la place de celle qui est affichée.

✅ Quand Windows demande si `adhoc-remotedesk` peut recevoir des connexions, l’utilisateur distant l’autorise pour les réseaux privés.

❌ Un Wi-Fi invité garde souvent ses appareils séparés : utilisez le Wi-Fi principal.

<a id="way-2"></a>

### 2️⃣ Depuis Internet

Utilisez cette méthode quand l’ordinateur distant peut être joint à une adresse publique. Ce peut être l’adresse propre de l’ordinateur, comme en a un serveur loué.
Ou ce peut être l’adresse de son routeur, qui transmet le port 8765 à l’ordinateur.

1. **Sur le routeur de l’ordinateur distant**, ouvrez sa page web (en général `http://192.168.1.1`). Redirigez le port TCP `8765` vers l’adresse de l’ordinateur
   distant, par exemple `192.168.1.20`. Le menu s’appelle Port Forwarding, Virtual Servers ou NAT (redirection de ports, serveurs virtuels).
2. **Trouvez l’adresse publique.** Le routeur l’affiche sur sa page d’état. Ou ouvrez un site « quelle est mon adresse IP » sur l’ordinateur distant.
3. **L’utilisateur distant** démarre `adhoc-remotedesk`, appuie sur **2**, et autorise le programme dans le pare-feu, pour les réseaux publics aussi.
4. **Le programme** demande l’adresse publique à un serveur STUN. Puis il affiche le code de connexion avec cette adresse et le met dans le
   presse-papiers.
   Si aucune réponse n’arrive, le programme affiche le code de connexion avec `<public address>` dedans. L’utilisateur distant met l’adresse de l’étape 2
   à sa place : `203.0.113.7:8765/K7QM2XHP9RTA4WZD8CNE-24NDRCK9`.
5. **L’utilisateur distant** vous envoie le code de connexion.
6. **Vous** appuyez sur **2** sur la page et collez le code de connexion dans le champ sur sa flèche. La page se connecte.

✅ Un serveur avec une adresse publique n’a pas besoin de routeur. Seul le port 8765 doit être ouvert dans son pare-feu.

Si le routeur de l’ordinateur distant ne laisse pas entrer la page, la page marque l’ordinateur distant comme injoignable. Elle demande
`injoignable : le port est-il redirigé sur son routeur, et son adresse est-elle publique ?`

![Méthode 2 : le routeur de l’ordinateur distant ne laisse pas entrer la page, et la page dit quoi vérifier](../page-2-broken.svg)

❌ Parfois le fournisseur ne donne au routeur aucune adresse publique à lui (CGNAT). L’adresse de la page du routeur diffère alors
de l’adresse que montre « quelle est mon adresse IP », et la redirection ne peut pas fonctionner. Utilisez la méthode ③.

<a id="way-3"></a>

### 3️⃣ Par AdHoc Relay

Utilisez cette méthode quand l’ordinateur distant et votre appareil sont tous deux derrière un NAT, et que personne ne peut rediriger un port. Aucun des deux appareils n’a besoin
d’une adresse publique ni d’un port redirigé. Tous deux doivent seulement joindre un relais : un routeur OpenWrt ou un serveur Linux avec
[AdHoc Relay installé](https://github.com/AdHoc-Protocol/AdHocRelay#install). Le relais met les deux appareils en relation.

**Ce qu’il vous faut : un code de relais.** Le propriétaire du relais donne à l’utilisateur distant une ligne avec tout ce dont le programme a besoin :

- le mot de passe du relais, ou une clé,
- l’adresse du relais,
- le port de requêtes du relais.

Par exemple, `Tr7kQ2xZp4Lm9sWd👉router.example.org:40000👉`. Sur le routeur, la page d’AdHoc Relay copie cette ligne : **Ports**, puis
**Copy**. Sur un ordinateur Linux, `sudo adhoc-relay lines` l’affiche.

Le programme accepte n’importe quel [code d’AdHoc Relay](https://github.com/AdHoc-Protocol/AdHocRelay#the-lines). La première forme est
**① Un port donné à chaque démarrage**, pour un relais dont l’adresse ne change pas :

```text
Tr7kQ2xZp4Lm9sWd👉router.example.org:40000👉
```

Avec ce code, le programme réserve un port avec le mot de passe à chaque démarrage. Le code de connexion qu’il vous envoie,
`router.example.org:41933/…`, est donc différent à chaque démarrage.

**Un port dynamique ou un port fixe.** Le relais donne au programme son port de rencontre de l’une de ces deux manières :

- **Un port dynamique** : le code du relais contient le mot de passe du relais. Le programme obtient un nouveau port à chaque démarrage : l’utilisateur distant
  vous envoie donc un nouveau code de connexion à chaque fois.
- **Un port fixe** : le code du relais contient la clé d’un [port fixe](https://github.com/AdHoc-Protocol/AdHocRelay#fixed-ports), que
  le propriétaire du relais donne. Le programme obtient le même port à chaque démarrage : le code de connexion reste donc le même. Vous vous connectez à ce port
  encore et encore, et vous joignez toujours le même ordinateur.

✅ Utilisez un port fixe avec le programme [démarré par Windows comme service](#start-with-windows). Vous pouvez alors redémarrer l’ordinateur
distant et vous reconnecter sans personne sur place. Après le redémarrage, le service démarre le programme, et le code de connexion est le même.

<details>
<summary>Les autres formes du code du relais, et ses règles</summary>

**② Un [port fixe](https://github.com/AdHoc-Protocol/AdHocRelay#fixed-ports)**, la même forme avec la clé de ce port :

```text
Fx2pL8wNq7Rk3mZa👉router.example.org:40000👉
```

Le programme se lie avec la clé au port de requêtes, et le relais répond avec le port de cette clé. Le code de connexion
que le programme vous envoie, `router.example.org:41000/…`, a donc la même adresse et le même port à chaque démarrage. La clé d’un
[utilisateur](https://github.com/AdHoc-Protocol/AdHocRelay#users) se place au même endroit, à la place du mot de passe.

**③ L’adresse du relais [change](https://github.com/AdHoc-Protocol/AdHocRelay#a-relay-whose-address-changes)** :

```text
Tr7kQ2xZp4Lm9sWd🌐Rk8mP2qLx3Vb7NtY👉198.51.100.9:40000🌐40000👉
```

Ici 🌐 vient après le mot de passe à la place de 👉. Il dit au programme de lire l’adresse du relais :

- Entre les signes 🌐 : une clé de lecture, 👉, et le relais qui garde l’adresse, avec son port. Vous pouvez aussi y coller tel quel le code
  que le relais d’une adresse fixe a donné pour ce relais : `✏️Wk3vB9xQm5Tz2Lpe👀Rk8mP2qLx3Vb7NtY👉198.51.100.9:40000`.
  Le programme conserve la clé de lecture et le relais, et omet la clé d’écriture.
- Après le dernier 🌐 : le port de requêtes du relais, 40000.

💡 Quand vous donnez le relais par son adresse seule, le programme affiche cette forme une fois, sous le code de connexion qu’il vous envoie, avec
le port de requêtes rempli.

Le programme lit l’adresse à 198.51.100.9, port 40000. Il relit l’adresse toutes les 30 secondes et la suit. Quand le
code nomme plusieurs relais qui gardent l’adresse, chacun entre ses signes 🌐, le programme les interroge à tour de rôle.

Le code de connexion qu’il vous envoie ne change pas quand l’adresse change :

```text
🌐Rk8mP2qLx3Vb7NtY👉198.51.100.9:40000🌐41933👉/K7QM2XHP9RTA4WZD8CNE-24NDRCK9
```

À chaque connexion, la page lit l’adresse à 198.51.100.9 par HTTP, puis se connecte à celle-ci au port 41933. Pour cela, le
relais qui garde l’adresse doit répondre par HTTP : sur ce relais, **Paramètres > Ports > Lectures via HTTP**
([Une lecture depuis un navigateur](https://github.com/AdHoc-Protocol/AdHocRelay#a-read-from-a-browser)). C’est désactivé par défaut. Le
programme fait une lecture par HTTP avant d’afficher le code de connexion. Quand aucun relais ne répond, le code de connexion est `<its address now>:41933/…`, et un
nouveau code arrive quand l’adresse change. Le programme vous dit comment garder un seul code.

Avec la clé d’un port fixe à la place du mot de passe, le port du code est 41000, à chaque démarrage.

✗ Une page qui arrive par HTTPS ne peut pas lire par HTTP. Pour une telle page, le programme affiche un second code de connexion, avec l’adresse actuelle.

**Les règles du code.** Le code du relais a une seule forme pour tous les programmes qui l’acceptent : ce programme, les scripts du serveur AdHoc Relay,
et tout autre programme. Chaque programme lit le code de la même manière :

- Un mot de passe ou une clé fait 16 lettres et chiffres.
- Le relais est un nom ou une adresse IPv4.
- Un port va de 1 à 65535, sans zéro devant. Quand le code ne nomme aucun port, le port est 40000.
- Vous pouvez omettre le 👉 final.
- Vous pouvez saisir 👉 et 🌐 sous la forme `>` et `@`, comme les cas de `lines.tsv` sont écrits. Le programme conserve et affiche les emoji.

Tous les cas sont dans [`docs/lines.tsv` d’AdHoc Relay](https://github.com/AdHoc-Protocol/AdHocRelay/blob/main/docs/lines.tsv).

`host/src/lines.tsv` est une copie de ce fichier, et le programme lit chaque cas comme le fichier le dit. La mise en relation elle-même vient du
runtime d’AdHoc avec lequel le protocole est généré (`host/protocol/lib/network/TCP/relay.rs`). Pour les mêmes clés, le programme
envoie au relais les mêmes octets que ceux que montre [`docs/vectors.tsv`](https://github.com/AdHoc-Protocol/AdHocRelay/blob/main/docs/vectors.tsv).

</details>

**Les étapes :**

1. **L’utilisateur distant** démarre `adhoc-remotedesk` et appuie sur **3**.
2. Le programme demande à quoi mène le relais. **L’utilisateur distant** appuie sur **1**, AdHoc RemoteDesk. Pour **2** (Bureau à distance de Windows) et **3** (un autre port), voir
   [Le relais pour d’autres serveurs](#relay).
3. La première fois, le programme demande le relais. **L’utilisateur distant** colle le code du relais, tel que son propriétaire l’a donné.
4. **Le programme** affiche un code de connexion pour vous, le met dans le presse-papiers, et vous attend aussitôt.
5. **L’utilisateur distant** vous envoie le code de connexion, avec le jeton dedans, par messagerie ou par e-mail.
6. **Vous** appuyez sur **3** sur la page et collez le code de connexion entier, tel qu’il est arrivé, dans le champ sur sa flèche. La page se connecte.

À l’étape 3, après que l’utilisateur distant a collé le code du relais, le programme ne demande plus rien. Le programme retient le code : la fois
suivante, **Enter** suffit. À l’étape 4, le programme affiche ceci :

```text
 📨 Send this line to whoever connects:
    ╭──────────────────────────────────────────────────────────╮
    │  router.example.org:41933/K7QM2XHP9RTA4WZD8CNE-24NDRCK9  │
    ╰──────────────────────────────────────────────────────────╯
 📋 It is in your clipboard already: just paste it into a message.

 👀 Waiting for whoever connects…
```

Pendant que la page se connecte, elle dessine le chemin de la connexion : jusqu’au relais par Internet, puis de nouveau vers
l’ordinateur distant :

![Méthode 3 sur la page : le code de connexion monte jusqu’au relais par Internet et redescend vers l’ordinateur distant](../page-3-connecting.svg)

**Où vont les données.** D’abord, la page et le programme se rejoignent au relais. Les données passent le relais dans son noyau, comme par un port
redirigé. Ensuite, la page et le programme essaient de se rejoindre directement, en contournant le relais. Ils le font comme avec la [méthode ④](#way-4), mais ils
envoient leurs deux codes dans la session chiffrée : personne n’envoie donc de codes à la main :

- Quand ils se rejoignent, la session passe à la méthode directe, et le relais ne porte plus rien.
- Quand ils ne peuvent pas se rejoindre, par exemple derrière deux NAT symétriques, la session reste sur le relais.
- Quand 2 rencontres de cette page, ou 8 rencontres de toutes les pages, sont en cours, le programme n’en démarre pas de nouvelle, et
  la session reste sur le relais.
- Quand le chemin direct se rompt, la page se connecte de nouveau par le relais et essaie de nouveau le chemin direct.
- Tant que la session est sur le chemin direct, le pointeur et le son peuvent passer en datagrammes : voir [Le canal de
  datagrammes](#way-4-datagrams).

La barre de la page montre le chemin actuel : **Direct** ou **Via le relais**.

✅ L’utilisateur distant envoie le code de connexion dans un message privé, car celui qui a le code peut essayer le jeton qu’il contient.

**Autres façons de donner le relais.** L’utilisateur distant peut aussi saisir seulement l’adresse du relais. Le programme demande alors le
mot de passe ou la clé (16 caractères). Depuis une console ou un script, utilisez cette commande :

```text
adhoc-remotedesk --relay 'Tr7kQ2xZp4Lm9sWd👉router.example.org:40000👉'
```

Mettez le code du relais entre guillemets. Sans guillemets, un `>` saisi à la place de 👉 est une redirection du shell. Utilisez des guillemets simples dans PowerShell et dans les
shells de Linux et de macOS, et des guillemets doubles dans `cmd`.

Sur le téléphone, collez le code du relais dans le champ du relais. L’application déplace le mot de passe ou la clé dans son propre champ.

**Combien de temps le code de connexion fonctionne.** Le code de connexion fonctionne tant que le programme s’exécute : des jours ou des semaines, même sans personne à l’ordinateur distant.
Après son démarrage, le programme n’a besoin de rien d’autre, et personne n’a besoin d’appuyer sur quoi que ce soit là-bas.

Pendant que le programme attend, il tient un port au relais (il lie le port) et garde le port ouvert avec des coups (de petits paquets).
Après chaque rencontre, le programme frappe de nouveau aussitôt et attend au même port. Si la connexion se rompt, la page rappelle le
même code de connexion et retrouve l’ordinateur distant là. Un second observateur utilise aussi le même code de connexion.

Ces cas mettent fin au code de connexion, ou en donnent un nouveau :

- **Le programme s’arrête, ou l’ordinateur distant se met en veille.** Le relais garde le port pendant une minute après le dernier coup (le paramètre d’AdHoc
  Relay Hold, `wait`). Puis il donne le port à d’autres. Le programme empêche l’ordinateur de se mettre en veille de lui-même, mais une
  mise en veille demandée à la main, ou un capot fermé, le met quand même en veille.
- **Le relais redémarre, ou son mot de passe change.** Le programme se lie de nouveau de lui-même, avec le même id (8 octets aléatoires qu’il
  choisit à son démarrage). Si le relais n’a donné le port à personne d’autre entre-temps, le code de connexion reste. Sinon, le programme affiche
  un nouveau code de connexion.
- **Le programme redémarre.** Un nouveau démarrage obtient un nouveau port, donc un nouveau code de connexion. Mais quand le programme redémarre en
  administrateur, il se lie avec le même id et garde le port et le code de connexion. Avec un port fixe, le code de connexion reste aussi à un nouveau démarrage.

Quand le programme affiche un nouveau code de connexion, il le met aussi dans le presse-papiers. L’utilisateur distant vous envoie de nouveau le nouveau code de connexion.

<details>
<summary>Quand le programme se lie de nouveau de lui-même</summary>

Ces changements ne mettent pas fin au code de connexion, car le programme se lie de nouveau avec le même id :

- **L’adresse du relais change**, et le code du relais lit l’adresse. Le programme relit l’adresse toutes les 30 secondes,
  se lie à la nouvelle adresse avec le même id, et y obtient le même port. Le code de connexion avec 🌐 reste le même : la page lit la
  nouvelle adresse d’elle-même. Un code de connexion qui contient l’adresse change : le programme affiche le nouveau code de connexion et le met de nouveau dans le presse-papiers,
  et l’utilisateur distant vous l’envoie de nouveau.
- **L’adresse de l’ordinateur distant change.** Le relais refuse un coup venant d’une adresse depuis laquelle le port n’a pas été lié. Le
  programme se lie alors de nouveau aussitôt, avec le même id, et obtient le même port.
- **Une liaison régulière.** Le programme se lie de nouveau aussi souvent que le relais le dit (toutes les 30 minutes par défaut). Il se lie aussi de nouveau quand
  le port le refuse trois fois de suite.

</details>

<details>
<summary>Comment la mise en relation fonctionne, pas à pas</summary>

| Étape | Qui | Ce qui se passe |
|:--|:--|:--|
| | L’utilisateur distant | Démarre `adhoc-remotedesk` et appuie sur **3**. La première fois, colle le code du relais : le relais, son mot de passe et son adresse sur une seule ligne |
| ① | Le programme | Lie un port au port de requêtes du relais. Il envoie l’id de sa clé, son propre id (8 octets aléatoires de ce démarrage) et 8 octets de HMAC. La clé fait le HMAC des deux id et de l’adresse à laquelle le relais voit le programme.<br>La clé elle-même n’est jamais envoyée.<br>Le relais répond avec un port que personne d’autre ne tient (`41933` dans le code de connexion), donné à cet id. Ou il répond avec le port fixe de la clé.<br>La réponse dit aussi à quelle fréquence frapper, combien dure un essai d’appel, et à quelle fréquence se lier de nouveau. La clé signe la réponse, et le programme n’accepte pas de réponse sans cette signature |
| ② | Le programme | Affiche le code de connexion et le met dans le presse-papiers |
| ③ | Le programme | Frappe au port toutes les 20 secondes, même pendant qu’il appelle. Un coup est de 16 octets de HMAC de l’id, du port et de l’adresse, refaits à chaque liaison.<br>À partir de là, le programme appelle le port : un essai de 31 secondes au plus après l’autre.<br>Il appelle et frappe depuis un même port source, aux moments que le relais a donnés. Comme le programme appelle vers l’extérieur, son propre NAT laisse entrer la réponse.<br>Seule l’adresse qui a frappé peut attendre au port (depuis ce port source, quand son NAT garde le port). Un inconnu qui trouve le port, ou un observateur derrière le même NAT, ne prend jamais la place du programme |
| ④ | L’utilisateur distant | Vous envoie le code de connexion, avec le jeton dedans, par messagerie ou par e-mail |
| ⑤ | Vous | Appuyez sur **3** sur la page et collez le code de connexion entier, tel qu’il est arrivé, dans le champ sur sa flèche. La page se connecte |
| ⑥ | Le relais | Joint les deux tentatives en une seule connexion, dans son noyau. À partir de là, il passe les données comme un port redirigé |
| ⑦ | La page et le programme | Vérifient la clé et le jeton, puis montrent l’écran : voir [Quand vous vous connectez](#when-you-connect). Le relais ne lit rien, car les données sont chiffrées entre la page et le programme |
| ⑧ | La page et le programme | S’envoient leurs codes WebRTC dans la session et essaient de se rejoindre directement. Quand ils se rejoignent, la page se reconnecte sur le chemin direct et quitte le relais. Quand ils ne se rejoignent pas, la session reste sur le relais |

Le [README d’AdHoc Relay](https://github.com/AdHoc-Protocol/AdHocRelay#how-it-works) montre comment le relais laisse passer la connexion
à travers les deux NAT.

</details>

<details>
<summary>Pourquoi AdHoc Relay, et non un serveur TURN ou un VPN</summary>

| | Un serveur TURN ou un VPN | AdHoc Relay |
|:--|:--|:--|
| Ports redirigés chez les particuliers | Aucun | Aucun |
| La vidéo en route | Un programme au milieu la reçoit et la renvoie | Le noyau du relais la fait passer, comme un port redirigé. Aucun programme ne s’interpose |
| Charge au milieu | Élevée : chaque octet | Comme pour un port redirigé : un enregistrement par connexion, et rien n’est copié. Un routeur faible porte beaucoup de connexions |
| Ce dont le milieu a besoin | Un serveur dimensionné pour le trafic | Un petit serveur Linux, ou le routeur OpenWrt d’un domicile avec une adresse publique |
| Vitesse | Le programme du relais peut être la partie la plus lente | Seul compte le réseau vers le relais et depuis lui. Rien n’attend un programme |

</details>

<a id="relay"></a>

#### Le relais pour d’autres serveurs

Le relais peut aussi mener à un autre serveur sur l’ordinateur distant ou dans son réseau, au lieu d’AdHoc RemoteDesk. Par exemple,
il peut mener à Bureau à distance de Windows, à SSH ou à un serveur VNC. Vous vous connectez avec le programme propre à ce serveur, non avec la page.
Sur l’ordinateur distant, `adhoc-remotedesk` ne fait que joindre à ce serveur celui qui arrive par le relais, et fait passer les octets
sans les changer. La page, le jeton et la clé d’AdHoc RemoteDesk n’y prennent aucune part : c’est ce serveur lui-même qui vérifie qui arrive.

Après que l’utilisateur distant a appuyé sur **3**, le programme demande à quoi mène le relais :

```text
 🤝 Use AdHoc Relay as the way to:
    1  🖥️  AdHoc RemoteDesk           the page of AdHoc RemoteDesk, as on the other ways
    2  🪟  Windows Remote Desktop     Remote Desktop Connection ( mstsc ): a long, strong password on the account is a must
    3  🔌  Another port               of this computer or of its network: you type which
```

| Appuyez sur | Il mène à | Vous vous connectez avec |
|:--|:--|:--|
| **1** | AdHoc RemoteDesk | La page, comme plus haut |
| **2** | Bureau à distance de Windows, au port 3389 de l’ordinateur distant | **Connexion Bureau à distance** (`mstsc`) sur votre ordinateur.<br>Dans **Ordinateur**, saisissez le code de connexion que le programme affiche, `router.example.org:41933` |
| **3** | Le port que l’utilisateur distant saisit :<br>`22` sur l’ordinateur distant, ou `192.168.1.5:5900` dans son réseau | Le programme de ce serveur :<br>`ssh -p 41933 router.example.org`, ou un client VNC à `router.example.org:41933` |

Depuis une console ou un script, ajoutez `--forward` :

```text
adhoc-remotedesk --relay 'Tr7kQ2xZp4Lm9sWd👉router.example.org:40000👉' --forward 3389
```

Le programme affiche alors le code de connexion sans jeton, `router.example.org:41933`, et attend, comme avec la méthode ③. Après chaque connexion, il
attend de nouveau au même port, pour la connexion suivante ou pour la même après une coupure.

Le programme joint au plus 64 connexions à ce serveur à la fois. Il ferme une connexion qui arrive quand 64 sont déjà jointes, et une
connexion dans laquelle aucun octet ne passe, dans un sens ou dans l’autre, pendant les 60 premières secondes.

Avec `adhoc-remotedesk`, les données de ces serveurs passent toujours par le relais. Les scripts d’AdHoc Relay se rejoignent directement quand les
deux le peuvent : [AdHoc Relay Server](https://github.com/AdHoc-Protocol/AdHocRelay#any-port-of-the-server) sur l’ordinateur distant,
et [AdHoc Relay Client](https://github.com/AdHoc-Protocol/AdHocRelay#adhoc-relay-client) sur le vôtre, avec le même jeton.

✅ Pour **2**, Bureau à distance doit être activé : Windows Pro ou supérieur, **Paramètres > Système > Bureau à distance**. Windows Famille n’a pas de Bureau
à distance : utilisez **1**. Quand rien ne répond au port 3389, le programme le dit à son démarrage.

✅ Le compte avec lequel vous vous connectez doit avoir un mot de passe, car Bureau à distance ne laisse entrer aucun compte sans mot de passe. Faites-le long : voir
l’avertissement ci-dessous.

✅ L’ordinateur distant reste allumé et éveillé tant que vous pouvez vous connecter. Un ordinateur en veille ne laisse entrer personne.

> [!WARNING]
> Donnez au compte Windows un long mot de passe avant d’utiliser **2**. Le port de rencontre est ouvert pendant tout le temps où le programme attend,
> et Connexion Bureau à distance ne peut pas frapper. Celui qui appelle ce port atteint donc la connexion de Windows, comme avec le port 3389 redirigé
> sur un routeur. Attendez-vous à des tentatives de devinette. Des programmes sur Internet essaient chaque port de chaque adresse. Quand un port répond comme Bureau
> à distance, ces programmes essaient des noms et des mots de passe, des milliers, jour et nuit. Le mot de passe est tout ce qui les arrête :
>
> - Utilisez pour le compte un long mot de passe qui lui est propre : 16 caractères ou plus, ou quatre ou cinq mots au hasard. Ne l’utilisez nulle part ailleurs.
> - Ne vous connectez pas avec un compte nommé Administrator, admin ou user. Ces noms sont devinés en premier.
> - Gardez le code de connexion privé, et arrêtez le programme quand personne n’en a besoin.

AdHoc Relay bloque aussi une adresse qui fait plus de 5 connexions courtes (mots de passe refusés) à ce port
([Protection contre la devinette](https://github.com/AdHoc-Protocol/AdHocRelay#guard-against-guessing)). Mais le mot de passe reste la première défense.

<a id="way-4"></a>

### 4️⃣ Direct

Utilisez cette méthode quand les deux ordinateurs sont derrière un NAT et que vous n’avez pas de relais. La page et le programme se connectent directement, sans personne
entre eux. Vous n’installez rien, ne redirigez aucun port et ne louez rien.

**Sur l’ordinateur distant**, démarrez le programme et appuyez sur **4**. Depuis une console ou un script, utilisez cette commande :

```text
adhoc-remotedesk --direct
```

Le nombre de codes que vous échangez dépend du routeur de l’ordinateur distant :

| Le routeur de l’ordinateur distant | Codes | |
|:--|:--|:--|
| Ouvre un port vers le programme quand le programme le demande, et a une adresse publique | Un seul : `address:port/token`, comme avec la méthode ② | [Un seul code](#way-4-one) |
| N’ouvre aucun port, ou n’a pas d’adresse publique à lui | Deux : `rd1o.…` va à l’utilisateur distant, `rd1a.…` revient | [Deux codes](#way-4-two) |

Le programme le découvre de lui-même quelques secondes après son démarrage, et dit de quel cas il s’agit.

<a id="way-4-one"></a>

#### Un seul code : le routeur ouvre un port

Le programme demande à son routeur de rediriger le port 8765 vers le programme. C’est la redirection de port de la méthode ②, mais c’est le programme qui la fait,
et non une personne. Les routeurs acceptent de telles demandes dans trois protocoles, et le programme les parle tous : UPnP (la plupart des routeurs domestiques le
parlent), NAT-PMP et PCP. Dans ces mêmes protocoles, le programme demande aussi UDP sur le même numéro de port.

Le programme vérifie ensuite que l’adresse du routeur est publique, sans NAT du fournisseur avant le routeur. Quand le routeur a ouvert le
port et que son adresse est publique, le programme affiche le code de connexion de la méthode ② :

```text
 📨 Send this line to whoever connects:
    ╭──────────────────────────────────────────────────╮
    │  203.0.113.7:8765/K7QM2XHP9RTA4WZD8CNE-24NDRCK9  │
    ╰──────────────────────────────────────────────────╯
 📋 It is in your clipboard already: just paste it into a message.

 🔁 If that line does not connect: paste here the line from the page ( rd1o.… ), then Enter
```

1. **L’utilisateur distant** vous envoie ce code de connexion. Le programme l’a déjà mis dans le presse-papiers, avec le jeton dedans.
2. **Vous** appuyez sur **2** sur la page, car c’est un code de connexion de la méthode ②, et vous y collez le code de connexion. La page se connecte.

À partir de là, tout est comme avec la méthode ②. N’utilisez pas **4** pour ce code de connexion : avec **4**, le champ de la réponse n’apparaît qu’après que la page a créé
son propre code.

Le routeur garde le port pendant une heure, et tant que le programme s’exécute, il redemande le port toutes les demi-heures :

- Quand vous fermez le programme (avec **Ctrl+C** ou sa fenêtre), le programme ferme le port.
- Quand le programme s’arrête sans fermer le port, le routeur abandonne le port dans l’heure.
- Un routeur qui ne garde les ports que de façon permanente garde le port jusqu’au redémarrage du routeur.
- Quand le routeur donne un autre port après son redémarrage, le programme affiche le nouveau code de connexion.

✅ Quand Windows demande si `adhoc-remotedesk` peut recevoir des connexions, l’utilisateur distant l’autorise, pour les réseaux publics aussi.

✅ Un routeur qui ne répond pas a UPnP désactivé. Sa page web (en général `http://192.168.1.1`) a un interrupteur pour UPnP, souvent sous
Avancé ou NAT. Ou utilisez les deux codes, qui n’ont pas besoin d’UPnP.

❌ Depuis le même réseau, le code de connexion d’Internet peut ne pas se connecter, car beaucoup de routeurs ne renvoient pas leur propre adresse vers l’intérieur.
Avec la méthode ④, le programme n’affiche pas de code de connexion pour ce réseau, mais il attend aussi pour la méthode ①. Dans le même réseau, appuyez donc sur **1** sur la
page. Collez ensuite le code de connexion d’Internet avec deux changements : l’adresse de l’ordinateur distant dans ce réseau, et le port 8765. Gardez la partie
après `/` telle quelle, par exemple `192.168.1.20:8765/K7QM2XHP9RTA4WZD8CNE-24NDRCK9`. La [méthode ①](#way-1) montre comment trouver cette
adresse.

Quand le routeur n’ouvre aucun port, ou que sa propre adresse n’est pas publique (un NAT du fournisseur est devant), utilisez les deux codes.

<a id="way-4-two"></a>

#### Deux codes : la page et le programme se rejoignent par WebRTC

La page et le programme se rejoignent par WebRTC, comme le fait un appel vidéo dans un navigateur. Le navigateur a WebRTC intégré, et le programme a
le sien. Les deux demandent à des serveurs STUN publics et gratuits l’adresse à laquelle Internet les voit. Un serveur STUN ne dit à un ordinateur que
cette adresse. L’écran et la saisie passent directement entre la page et le programme.

Vous et l’utilisateur distant échangez à la main deux courts codes, par n’importe quelle messagerie :

- Le code `rd1o.…` de la page va de vous à l’utilisateur distant.
- La réponse `rd1a.…` du programme vous revient, avec le jeton dedans.

1. **L’utilisateur distant** démarre `adhoc-remotedesk` et appuie sur **4**. Le programme interroge ses 11 serveurs STUN et attend le code
   de la page. Quand le routeur n’a ouvert aucun port, le programme affiche ceci :

   ```text
    📥 Paste here the line from the page ( rd1o.… ), then Enter
    💡 On the page: 4, then Make the line - it goes into the clipboard there
   ```

2. **Vous** appuyez sur **4** sur la page, puis sur **Créer le code** sur la flèche ①. Le navigateur demande aux quatre serveurs STUN de la page l’adresse de votre
   appareil. Sur l’image, chaque serveur reçoit ✓, ou devient pâle avec ✕.
3. **Vous** envoyez le code `rd1o.…` de la page à l’utilisateur distant, par messagerie ou par e-mail. La page a déjà mis le code dans le presse-papiers. Si
   le navigateur ne laisse pas la page accéder au presse-papiers, appuyez sur **Mettre dans le presse-papiers**.

   La page montre alors quels serveurs STUN ont répondu, votre code en route vers l’utilisateur distant, et l’attente de la réponse :

 ![Méthode 4 sur la page : les serveurs STUN ont répondu, la page a envoyé son code, et la page attend la réponse](../page-4-waiting.svg)

4. **L’utilisateur distant** colle votre code dans la fenêtre du programme et appuie sur **Enter**. Le programme interroge les serveurs STUN qui
   ont répondu à son démarrage. Puis il affiche sa réponse `rd1a.…` avec le jeton dedans, et met la réponse dans le presse-papiers.

   À partir de là, le programme envoie chaque seconde un court paquet aux adresses de la page. Le NAT de l’ordinateur distant
   s’ouvre ainsi pour ces adresses et laisse entrer la page.

5. **L’utilisateur distant** vous renvoie la réponse depuis le presse-papiers, dans un message privé. Faites-le dans les 15 minutes, car
   le programme attend la page aussi longtemps.
6. **Vous** collez la réponse sur la flèche ②, sur la même page. La page se connecte et attend une minute la mise en relation. Une page rechargée
   oublie à quel code la réponse correspond.
7. **La page et le programme** se rejoignent. Ensuite, la page vérifie la clé, envoie le jeton et montre l’écran (voir
   [Quand vous vous connectez](#when-you-connect)).

   Pour se rejoindre, ICE essaie les adresses des deux codes, paire par paire, et trouve un chemin à travers les deux NAT. DTLS chiffre ce chemin, et
   un canal de données s’ouvre.

La fenêtre du programme montre la réponse, puis la mise en relation :

```text
 ✅ The answer is ready
 📨 Send this line to whoever connects:
    ╭───────────────────╮
    │  rd1a.ERBmeVBk…   │
    ╰───────────────────╯
 📋 It is in your clipboard already: just paste it into a message.

 🤝 Met the page: straight, through both routers
```

Sur la page, la connexion est active. La page et le programme se sont rejoints directement, à travers les deux routeurs, et l’ordinateur distant vous a
laissé entrer :

![Méthode 4 sur la page : la page et le programme se sont rejoints directement à travers les deux routeurs, et la connexion est active](../page-4-alive.svg)

Chaque paire de codes sert une connexion. Un second observateur, ou le même observateur après une coupure, crée un nouveau code sur la
page et l’envoie. Le programme lit des codes dans sa fenêtre tant qu’il s’exécute, et chaque code reçoit sa propre réponse et sa propre mise en relation.

Une brève perte du réseau ne termine pas la session, par exemple un passage du Wi-Fi aux données mobiles. Le programme attend la page jusqu’à
20 secondes, et la page attend le programme 15 secondes. Quand le programme entend de nouveau la page, depuis sa nouvelle adresse, la session
continue. Le canal de données est réglé pour les liaisons longues : il garde plus de données en transit avant que la page les acquitte.

Les deux codes fonctionnent aussi dans un seul réseau, car la réponse porte l’adresse de l’ordinateur distant dans ce réseau. Mais la méthode ① est
plus simple dans ce cas. Avec `--direct`, le programme attend aussi à `--listen` les méthodes ① et ② pendant tout ce temps. Il affiche leurs codes de connexion quand
son routeur a ouvert un port.

✅ L’utilisateur distant envoie la réponse dans un message privé, car la réponse porte le jeton.

❌ Un téléphone sur un réseau mobile ne peut pas rejoindre directement un routeur qui ne laisse entrer que ce qu’il a demandé. Le réseau du téléphone donne au
téléphone un nouveau port pour chaque adresse. Le routeur abandonne les paquets d’un port auquel il n’a pas écrit.

❌ Deux NAT symétriques ne peuvent pas non plus se rejoindre directement.

La page et le programme connaissent les deux côtés avant d’essayer de se rejoindre :

- La page renseigne sur son réseau quand elle crée son code.
- Le programme renseigne sur son routeur quand il démarre. Des serveurs STUN qui répondent depuis une autre de leurs adresses le montrent.
- Après que vous avez collé la réponse, la page dit aussitôt que la page et le programme ne se rejoindront pas.

Dans ces cas, utilisez la méthode ③.

<details>
<summary>Ce que portent les deux codes</summary>

| Code | Créé par | Ce qu’il contient | Longueur |
|:--|:--|:--|:--|
| `rd1o.…` | La page, quand vous appuyez sur **Créer le code** | Les adresses auxquelles les serveurs STUN ont vu votre appareil<br>Le nom et le mot de passe de la page pour cette rencontre<br>L’empreinte du certificat de la page | Environ 110 caractères |
| `rd1a.…` | Le programme, quand l’utilisateur distant colle le code de la page | La même chose pour le programme<br>L’adresse du programme dans son propre réseau, et son adresse IPv6 publique quand il en a une<br>Le jeton | Environ 160 caractères |

Chaque adresse ajoute environ 10 caractères.

Le code de la page ne porte pas l’adresse de votre appareil dans son propre réseau, car le navigateur cache cette adresse. Chaque code contient
jusqu’à quelques adresses. Les serveurs STUN peuvent voir un ordinateur à plusieurs adresses quand son trafic sort par plusieurs chemins (par
exemple, un VPN pour certains sites). La page et le programme essaient chaque adresse.

</details>

<details>
<summary>Les serveurs STUN</summary>

Tous les serveurs STUN ne sont pas joignables de partout. Google est fermé en Chine continentale, et un serveur en Chine peut être lent à l’étranger ou
indisponible. Pour cette raison, la page et le programme interrogent chacun plusieurs serveurs, et continuent avec ceux qui répondent :

| Où | Le programme interroge | La page interroge |
|:--|:--|:--|
| Dans le monde entier | Google, Cloudflare, Twilio, Nextcloud, sipgate | Google, Cloudflare |
| Chine continentale | Xiaomi, Bilibili, Mango TV, Douyu, Tencent | Xiaomi |
| Hong Kong | Amazon (région ap-east-1) | Amazon (région ap-east-1) |

- Le programme interroge ses 11 serveurs quand il démarre, et garde ceux qui répondent, le plus proche d’abord. À chaque rencontre, il
  n’interroge de nouveau que ces serveurs. L’adresse que voit Internet dépend du socket, et chaque rencontre a son propre socket.
- La page interroge ses quatre serveurs en même temps à chaque fois que vous appuyez sur **Créer le code**, et les attend 4 secondes au plus.
  La page a moins de serveurs parce qu’à partir de cinq serveurs, un navigateur ralentit sa recherche.

</details>

<a id="way-4-datagrams"></a>

#### Le canal de datagrammes : pointeur et son

Quand la session utilise le chemin direct, la page et le programme ouvrent un second canal de données. Ce canal porte des
datagrammes. Un datagramme est un paquet isolé que le réseau ne renvoie pas s’il est perdu. Le canal utilise la même connexion que
la session, donc il n’ouvre aucun port.

**Où il fonctionne**

- Il fonctionne sur la méthode ④, et sur la méthode ③ après que la session passe au chemin direct.
- Il ne fonctionne pas à travers le relais, ni sur la méthode ① ni sur la méthode ②. Là, toutes les données passent par le flux.
- Le navigateur de la page doit prendre en charge les canaux de données WebRTC. La page et le programme doivent être de la même
  version.

**Ce qu’il porte.** Le canal porte seulement des données qu’une valeur plus récente remplace :

- la position de votre pointeur, de la page vers l’ordinateur distant ;
- la position du pointeur de l’ordinateur distant, de l’ordinateur distant vers la page ;
- le son de l’ordinateur distant, de l’ordinateur distant vers la page ;
- votre microphone, de la page vers l’ordinateur distant.

Tout le reste reste sur le flux : les boutons et la molette de la souris, les touches, le texte, la saisie tactile, la vidéo, le
presse-papiers et les fichiers. La qualité de la vidéo ne change pas. Le journal de l’activité des fichiers ne change pas.

**Comment il aide.** Sur une liaison qui perd des paquets, un paquet perdu retarde, sur le flux, toutes les données qui le
suivent. Sur le canal de datagrammes, un paquet perdu ne retarde rien. Le pointeur et le son restent à jour. Quand un paquet de
son est perdu, la page et le programme reconstituent le son de ce paquet, donc le son ne craque pas. Sur une liaison qui ne perd
aucun paquet, le canal ne change presque rien.

**Sécurité**

- Le canal est à l’intérieur de la même connexion chiffrée que le flux. Avant que le canal s’ouvre, le chemin direct vérifie la
  clé de chaque côté.
- Le programme accepte les datagrammes seulement de l’observateur qui s’est connecté avec le jeton.
- Le programme accepte le pointeur et le microphone seulement de l’observateur qui contrôle l’ordinateur. `--deny input` et
  `--deny microphone` s’appliquent aux datagrammes comme au flux.
- Le programme limite le nombre et la taille des datagrammes d’un observateur. Il abandonne les datagrammes au-delà de la limite,
  et le flux n’est pas touché.
- Le programme abandonne un datagramme qui n’est pas valide, et la session continue.

**Quand le canal n’est pas ouvert.** La session fonctionne toujours sur le flux, et le canal est un ajout. Quand le canal n’est
pas ouvert, qu’il se ferme, ou que l’autre côté ne le prend pas en charge, le pointeur et le son passent par le flux. Vous ne
voyez aucune erreur.

**Ce que vous voyez.** La ligne de statistiques de l’écran, sur la page, se termine par `pointeur et son : datagrammes` ou
`pointeur et son : flux`. La ligne montre cela seulement quand la session utilise le chemin direct. La fenêtre du programme
affiche une ligne quand le canal s’ouvre et une ligne quand il se ferme :

```text
 📡 Le pointeur et le son passent maintenant en datagrammes, hors du flux : un paquet perdu ne les retient plus
 📡 Le canal de datagrammes est fermé ( 1200 envoyés, 1196 reçus, 4 abandonnés ) : le pointeur et le son repassent par le flux
```

**Réglages et coût.** Aucun réglage n’est nécessaire, et le canal n’a besoin d’aucun port. Le canal démarre de lui-même. Quand le
pointeur ne bouge pas et qu’aucun son ne joue, le canal n’utilise ni processeur ni réseau, et il n’a aucun minuteur. Pour le
pointeur et le son ensemble, il utilise moins de 30 Ko par seconde, et rien de la bande passante du flux.

<a id="when-you-connect"></a>

## Quand vous vous connectez

Les mêmes étapes ont lieu avec chaque méthode. L’image les montre dans l’ordre : la connexion est chiffrée, l’ordinateur distant prouve
sa clé, la page envoie le jeton, et l’écran arrive :

![Quand vous vous connectez : la connexion est chiffrée, l’ordinateur distant prouve sa clé, la page envoie le jeton, et l’écran arrive](../connect.svg)

Le code de connexion porte une vérification de la clé de l’ordinateur distant. La vérification est formée des 8 caractères après le jeton et `-`, et ces
caractères sont les 40 premiers bits du SHA-256 de la clé.

Pendant la poignée de main, l’ordinateur distant prouve sa clé, et la page compare cette clé avec la vérification avant d’envoyer le jeton.
Si un autre ordinateur répond à cette adresse, sa clé ne correspond pas, et il ne reçoit aucun jeton. La page dit alors
`Ce n’est pas l’ordinateur du code`, et l’image le montre à l’ordinateur distant.

Vous ne comparez rien à la main. Le code de connexion est la preuve, car l’utilisateur distant vous l’a envoyé.

Si vous saisissez à la main un code de connexion sans la vérification, la page conserve la clé qu’elle a vue en premier à cette adresse. Plus tard, la page refuse
une autre clé à cette adresse. Si l’ordinateur distant a reçu une nouvelle clé volontairement (un nouveau `host.key`), appuyez une fois sur
**Oublier la clé de cet ordinateur distant**. Un code de connexion avec la vérification n’a pas besoin de cette étape, car le code indique la nouvelle clé.

<a id="your-computers"></a>

## Vos ordinateurs

La page conserve les ordinateurs auxquels vous vous êtes connecté, chacun sous un nom que vous lui donnez, comme **Portable de maman** ou **Bureau**.
La liste est en haut de la page, au-dessus des quatre méthodes. Appuyez sur un nom pour vous connecter : la page utilise la méthode et le code de connexion propres à cet ordinateur.

| Quoi | Comment |
|:--|:--|
| Ajouter un ordinateur | Appuyez sur **📷 Scanner** sur le champ du code de connexion, et pointez le téléphone vers le QR code dans la fenêtre du programme.<br>La page demande **De quel ordinateur s’agit-il ?**. Saisissez un nouveau nom, ou appuyez sur un nom que vous avez.<br>Quand le code de connexion a une adresse qui est déjà dans la liste, la page propose le nom de cette adresse |
| Lui donner son nouveau code | Le code de connexion change après un [nouveau jeton](#new-token), et à chaque démarrage avec la méthode ③ et un port dynamique.<br>Appuyez sur **📷 Mettre à jour** sur l’ordinateur et lisez de nouveau le QR code : le même nom reçoit le nouveau code.<br>Ou scannez avec **📷 Scanner** et appuyez sur le nom de l’ordinateur |
| Voir son code | **Code** affiche le code de connexion sous le nom, et le masque de nouveau |
| L’emporter sur votre ordinateur | Appuyez sur **Copier**, ou sur **Envoyer** sur un téléphone (vers une messagerie ou un e-mail).<br>Sur votre ordinateur, collez le code de connexion dans la page qui s’y trouve |
| Le réveiller | **⏰ Réveiller** : un autre ordinateur de son réseau, connecté et contrôlé depuis cette page à ce moment, lui envoie le signal de Wake-on-LAN.<br>Le bouton apparaît pour un ordinateur qui a communiqué sa carte réseau quand vous vous êtes connecté à lui |
| Lui donner un autre nom | ✎ |
| L’oublier | ✕ |

✅ Pour réveiller un ordinateur, activez Wake-on-LAN pour sa carte réseau à deux endroits. L’un est son BIOS ou UEFI. L’autre est le
pilote de la carte sous Windows : **Gestion de l’alimentation** (**Power Management**), **Autoriser ce périphérique à sortir l’ordinateur du mode veille** (**Allow this device to wake the computer**). Un ordinateur sur câble se réveille plus
sûrement qu’un ordinateur en Wi-Fi.

La page conserve aussi un code de connexion que vous collez à la main, après que l’ordinateur distant vous a laissé entrer. La page le conserve sous le nom que
l’ordinateur distant indique, et ✎ lui donne votre nom. La réponse `rd1a.…` de la méthode ④ ne vaut que pour une seule rencontre. Quand vous scannez la réponse,
elle va dans son champ et se connecte, mais la page ne la conserve pas.

La page conserve 20 ordinateurs, le dernier utilisé en premier, dans le navigateur où vous ouvrez la page. Un autre navigateur ou un autre appareil a
sa propre liste.

**📷 Scanner** affiche la caméra sur la page quand le navigateur le permet :

- Une page ouverte depuis le dossier Téléchargements d’un téléphone n’a pas de caméra. **📷 Scanner** ouvre alors l’application caméra du téléphone. Vous prenez une photo du
  code, et la page lit le code sur la photo.
- Sur un ordinateur sans caméra, **📷 Scanner** demande une image, par exemple une capture d’écran de la fenêtre du programme.

Le lecteur de code propre au navigateur lit le code quand le navigateur en a un (Chrome sur Android). Sinon, la page lit le code elle-même.

### La langue de la page

La page parle dix langues : l’anglais (English), le chinois simplifié (简体中文), le chinois traditionnel (繁體中文), le japonais (日本語), le coréen (한국어),
l’allemand (Deutsch), le français (Français), l’espagnol (Español), le portugais (Português) et l’italien (Italiano). Elle prend la langue de votre
navigateur. Quand la langue du navigateur n’est pas l’une d’elles, la page parle anglais. Les mêmes dix langues sont utilisées pour ce guide : voir la
liste des langues en haut.

Pour changer de langue, utilisez la liste en haut à droite de la page. Dans une session, appuyez sur ⋯ dans la barre : la liste est
en bas du menu ⋯. La page conserve votre choix dans le navigateur. La page d’accueil change aussitôt. Un ordinateur déjà ouvert
change de langue quand vous vous y connectez de nouveau.

La page ne traduit pas ce qui vient de l’ordinateur distant : les noms des fichiers et des dossiers, le nom de l’ordinateur, et les
messages du navigateur. L’image de la console du programme sur le schéma reste en anglais.

### La langue du programme

Le programme et l’application Android parlent les mêmes dix langues que la page. Le programme prend la langue du système. L’application prend
la langue du téléphone, ou la langue que vous choisissez pour l’application dans les réglages d’Android. Quand la langue du système n’est
pas l’une des dix, le programme parle anglais.

Pour changer la langue du programme, appuyez sur **6** à la première question et choisissez une langue dans la liste. Le programme garde votre
choix dans `adhoc-remotedesk.settings`. Depuis une console ou un script, utilisez `--lang <code>` (voir [Options du programme](#program-options)).
Les lignes de l’[activité des fichiers](#file-activity) restent en anglais dans toutes les langues, car d’autres programmes peuvent les lire.

<a id="in-a-session"></a>

## Dans une session

Pendant une session, la barre de la page recouvre le haut de l’écran de l’ordinateur distant. Pour masquer la barre et obtenir tout l’écran,
tirez la barre vers le haut par sa poignée, ou appuyez sur la poignée. La poignée est la courte languette à trois traits sous la barre. Tirez ou appuyez sur la
poignée de nouveau pour ramener la barre. La page retient l’endroit où vous avez laissé la barre.

À gauche de la barre, vous voyez :

- un point : vert quand vous contrôlez, bleu quand vous observez, jaune quand la page se reconnecte
- un petit point pour la liaison vidéo : vert (**Liaison vidéo : bonne**), ambre (**Liaison vidéo : lente**) ou rouge (**Liaison vidéo : faible**).
  Maintenez la souris dessus pour lire les mots
- le nom de l’ordinateur
- la méthode de la session : **Direct**, ou **Via le relais** avec la méthode ③ jusqu’à ce que la page et le programme se rejoignent directement
- qui observe et qui contrôle
- **Prendre le contrôle**, quand vous ne faites qu’observer

À droite se trouvent les boutons, chacun avec une icône. Maintenez la souris sur un bouton pour voir une bulle d’aide qui dit ce que fait le bouton :

| Bouton | Ce qu’il fait |
|:--|:--|
| ◁ ○ □ | Un téléphone seulement : les boutons Retour, Accueil et Applications récentes du téléphone |
| ⌨ | Un appareil à écran tactile seulement : affiche ou masque le clavier à l’écran.<br>Un appui sur l’écran n’ouvre pas le clavier |
| ✏️ | Votre souris ou votre doigt dessine sur l’écran de l’ordinateur distant et ne le contrôle pas (voir [Dessiner sur l’écran](#drawing-over-the-screen)).<br>Quand le dessin est activé, ➚ dessine des flèches, et le bouton rond change la couleur |
| 🔊 | Active ou désactive, sur votre appareil, le son de l’ordinateur distant.<br>Désactivé à la connexion |
| 🎤 | Joue votre microphone par les haut-parleurs de l’ordinateur distant.<br>Désactivé à la connexion |
| ⬆ | Envoie des fichiers de votre appareil vers le dossier Téléchargements de l’ordinateur distant.<br>Vous pouvez aussi déposer des fichiers et des dossiers sur l’écran (voir [Les fichiers par glisser-déposer](#files-by-drag-and-drop)) |
| ⬇ | L’utilisateur distant choisit un fichier, et la page l’enregistre sur votre appareil.<br>Avec un dossier de réception (voir plus bas), la page l’y écrit |
| 📁 | Ouvre le panneau de fichiers : les disques et les dossiers de l’ordinateur distant (voir [Le panneau de fichiers](#the-file-panel)).<br>Seul l’observateur qui contrôle le voit, et seulement quand l’utilisateur distant active **Browse** |
| **Entier / 1:1 / %** | Comment l’écran distant s’adapte à votre fenêtre : tout l’écran, 1:1, ou votre zoom en pourcentage.<br>Voir la liste sous ce tableau |
| ⛶ | Plein écran.<br>**Alt+Tab**, la touche Windows et d’autres touches du système vont aussi à l’ordinateur distant |
| ⋯ | Le bouton à trois points. Il ouvre le menu des paramètres que vous ne changez que de temps en temps (voir plus bas) |
| Prise rouge | Déconnecte |

Le bouton **Entier / 1:1 / %** et la vue :

- **Entier** : l’écran de l’ordinateur distant tient dans votre fenêtre.
- **1:1** : un pixel de l’écran distant est un pixel de votre écran, et le texte est aussi grand que sur l’ordinateur distant. Utilisez cette
  vue pour voir un grand écran depuis un petit. Déplacez le pointeur ou un doigt vers un bord de la fenêtre, et la vue se déplace dans ce sens.
- **%** : votre zoom. Écartez ou rapprochez deux doigts pour zoomer la vue autour du point entre eux, comme dans AnyDesk. Le bouton
  montre alors le zoom en pourcentage.
- Deux doigts qui se déplacent ensemble déplacent une vue zoomée ou une vue 1:1. Quand tout l’écran est visible, ils font défiler l’écran de
  l’ordinateur distant.
- Sur un pavé tactile, un pincement zoome la vue comme le font deux doigts.
- Appuyez sur le bouton pour passer de **Entier** à **1:1**. Quand vous appuyez dessus après un zoom, vous revoyez tout l’écran.
- Quand la densité de pixels de votre fenêtre change (le zoom du navigateur, ou la fenêtre passe sur un autre écran), la vue 1:1
  et **Ajuster** la suivent.
- La page retient Entier et 1:1 pour la fois suivante.

Le menu ⋯ :

| Élément | Ce qu’il fait |
|:--|:--|
| Les chiffres en haut | La taille de l’image, les images par seconde, la vitesse du réseau, et la durée de la capture, de l’encodage et du décodage |
| La liste des écrans | Affiche un autre écran de l’ordinateur distant.<br>L’écran sur lequel travaille l’utilisateur distant est marqué |
| **Ajuster** | La résolution de l’ordinateur distant suit la taille de votre fenêtre.<br>Quand vous le désactivez ou que vous partez, la résolution revient à ce qu’elle était |
| **Auto · 60 fps** | Fixe le maximum d’images par seconde que l’ordinateur distant envoie.<br>Chaque appui le change : **30 fps**, puis **60 fps**, puis de nouveau **Auto**.<br>**Auto** suit la fréquence de rafraîchissement de votre écran, jusqu’à 120.<br>Plus d’images est plus fluide, mais cela prend plus de réseau et plus de l’ordinateur distant.<br>La page retient le choix |
| **Débit : auto** | Fixe le maximum que la vidéo peut prendre de votre réseau.<br>Chaque appui le change : **Débit : jusqu’à 8 Mbit/s**, puis 4, 2 et 1 Mbit/s, puis de nouveau **Débit : auto**.<br>Avec **auto**, le programme suit de lui-même la vitesse de votre réseau.<br>La page retient le choix |
| **Saisir la sélection** | Prend les fichiers sélectionnés dans un gestionnaire de fichiers de l’ordinateur distant, comme l’Explorateur. Sélectionnez-les d’abord là-bas.<br>Le point est l’endroit où votre pointeur a survolé l’écran en dernier. Les fichiers arrivent comme les fichiers que l’utilisateur distant a copiés : voir **Enregistrer ici** plus bas.<br>Quand rien n’y est sélectionné, la barre dit **Rien n’est sélectionné sur l’ordinateur distant**.<br>Seul l’observateur qui contrôle voit cet élément |
| **Attraper des fichiers** | Permet à l’utilisateur distant de vous envoyer des fichiers par glisser-déposer. Une petite zone s’affiche en bas à droite de l’écran de l’ordinateur distant. L’utilisateur distant y fait glisser des fichiers depuis une fenêtre, et ils arrivent sur votre appareil. La zone reste pour d’autres dépôts jusqu’à ce que vous appuyiez de nouveau sur l’élément : il dit alors **Ne plus attraper**.<br>La zone fonctionne quand le programme s’exécute dans la session de l’utilisateur qui est assis là. Seul l’observateur qui contrôle voit cet élément, et seulement quand l’utilisateur distant laisse passer les fichiers et le presse-papiers |
| **Dossier de réception : aucun** | Choisit un dossier de votre appareil pour les fichiers que l’ordinateur distant envoie. L’élément montre alors le nom du dossier après **Dossier de réception :** (voir [Les fichiers par glisser-déposer](#files-by-drag-and-drop)).<br>**Ne pas utiliser le dossier de réception** oublie le dossier. Chrome et Edge sur un ordinateur seulement |
| **Intervertir Ctrl et Cmd** | Sur un Mac seulement. Cmd envoie Ctrl à l’ordinateur distant, et Ctrl envoie la touche Windows. Utilisez-le avec un ordinateur distant sous Windows ou Linux, pour que Cmd+C y copie.<br>La page retient le choix |
| **Verrouiller le pointeur** | Votre souris déplace le pointeur de l’ordinateur distant sans limites, pour les jeux et la 3D.<br>**Esc** libère le pointeur |
| **Demander les droits admin** | Sous Windows, l’utilisateur distant est invité à confirmer.<br>Vous pouvez alors aussi travailler dans les programmes qui s’exécutent en administrateur |
| **Ctrl+Alt+Del** | Envoie Ctrl+Alt+Del : le clavier de votre appareil ne le peut pas, car son propre système le prend.<br>Sous Windows, cela fonctionne quand le programme s’exécute comme service ([Démarrer avec Windows](#start-with-windows)) |
| **Confidentialité : non / oui** | Windows : l’écran de l’ordinateur distant devient noir pour les personnes qui sont devant lui, et sa propre souris et son propre clavier ne font rien. Vous le voyez et le contrôlez toujours.<br>Il se désactive quand vous partez ou qu’un autre observateur prend le contrôle |
| **Redémarrer l’ordinateur distant** | L’ordinateur distant redémarre après votre confirmation. Le travail non enregistré dans ses programmes est perdu.<br>Quand le programme s’exécute comme service, la page attend jusqu’à 10 minutes et se reconnecte |

Le menu ne propose que ce que l’utilisateur distant laisse faire aux observateurs ([Paramètres du programme](#settings-of-the-program)).

**Le codec.** L’ordinateur distant envoie de la vidéo H.265 quand son matériel graphique encode en H.265 et que votre navigateur la décode.
Sinon, il envoie du H.264. Vous ne choisissez pas : le programme et la page se mettent d’accord d’eux-mêmes. Quand plusieurs observateurs regardent un même
écran, tous reçoivent le codec que chacun d’eux décode.

Sur un écran étroit, comme celui d’un téléphone, la barre n’a pas de place pour les boutons de fichiers et le bouton de plein écran. Ces boutons sont aussi dans
le menu ⋯, et le nom de l’ordinateur est dans la bulle d’aide du point.

Aussi :

- **Clavier.** La disposition du clavier de l’ordinateur distant s’applique, comme si votre clavier était branché sur l’ordinateur distant.
- **Presse-papiers.** Le texte et les images copiés vont dans les deux sens. Une image passe en PNG, jusqu’à 16 Mo. Copiez une image sur votre appareil et appuyez sur
  **Ctrl+V** sur la page. L’image va dans le presse-papiers de l’ordinateur distant et est collée là où se trouve le focus là-bas. Le navigateur
  demande une fois l’autorisation de lire le presse-papiers.
- **Les fichiers par le presse-papiers, vers l’ordinateur distant.** Copiez des fichiers ou des dossiers dans le gestionnaire de fichiers de votre appareil, et appuyez sur
  **Ctrl+V** sur la page. Ils vont dans le presse-papiers de l’ordinateur distant. Le collage les place ensuite là où se trouve le focus là-bas, par exemple
  un dossier dans l’Explorateur ou un message dans une messagerie.
- **Les fichiers par le presse-papiers, depuis l’ordinateur distant.** Quand l’utilisateur distant copie des fichiers là-bas, la barre dit combien, et
  affiche **Enregistrer ici**. Avec un dossier de réception, les fichiers y vont aussitôt. Sans dossier de réception, appuyez sur **Enregistrer ici** et choisissez un dossier :
  les fichiers y vont, avec leurs dossiers. Un navigateur qui ne peut pas écrire dans un dossier les télécharge un par un à la place. Un nom déjà utilisé reçoit un numéro, comme dans le dossier de réception : un fichier enregistré ne remplace jamais un autre.
- **Toucher.** Jusqu’à dix doigts sous Windows et sous Linux avec Wayland.
- **Reconnexion.** Quand la connexion se rompt, la page réessaie 10 fois. Le premier essai vient après 0,4 seconde, et les
  suivants viennent à 2, 4, 8, 16 puis 30 secondes d’intervalle. Quand le réseau revient, la page réessaie aussitôt. Tant que l’onglet
  est masqué, la page n’essaie pas : elle essaie quand vous affichez l’onglet. Après un redémarrage que vous avez demandé, elle
  réessaie toutes les 10 secondes pendant 10 minutes.
- **Onglet masqué.** Tant que la page est dans un onglet en arrière-plan ou une fenêtre réduite, l’ordinateur distant n’envoie aucune vidéo et ne dépense
  rien pour elle. L’image revient quand vous revenez.
- **Réseau lent.** L’image devient plus grossière au lieu de traîner. L’ordinateur distant baisse la qualité quand le réseau prend du
  retard, et la remonte quand le réseau suit. Quand un observateur seul cesse un moment d’acquitter les images, le programme
  abandonne les images qui attendent et envoie une nouvelle image entière.
- **Réseau faible.** Quand la liaison vidéo reste faible pendant quelques secondes, la barre dit `Le réseau semble faible : l’image peut saccader.`
  une fois par session. Un bouton à côté, comme **Limiter le débit à 4 Mbit/s**, règle la limite de débit un cran plus bas (voir
  **Débit** dans le menu ⋯).
- **Une image figée.** La page surveille le décodeur vidéo de votre navigateur. Quand le décodeur se fige ou échoue, la page en crée
  un nouveau. Quand il échoue encore et encore, la page se reconnecte et vous le dit dans la barre. Quand H.265 échoue, la page se
  reconnecte et demande seulement du H.264, et vous le dit dans la barre. Elle garde ce choix pour cet ordinateur jusqu’à ce que
  vous fermiez l’onglet.
- **Écran allumé.** Tant qu’une session est active et que vous voyez la page, l’écran de votre appareil reste allumé. La page le demande
  au navigateur, quel que soit le réglage de batterie du téléphone.
- **Clavier du Mac.** Une touche que vous appuyez avec **Cmd** est relâchée avec **Cmd**, de sorte qu’aucune touche ne reste enfoncée sur
  l’ordinateur distant.

<a id="files-by-drag-and-drop"></a>

### Les fichiers par glisser-déposer

**Vers l’ordinateur distant.** Faites glisser des fichiers et des dossiers depuis votre gestionnaire de fichiers et déposez-les sur l’écran. Un dossier part avec tous
ses fichiers et ses dossiers, jusqu’à 100 000 fichiers en un seul dépôt. Le premier fichier d’un dépôt a une taille quelconque. Un fichier suivant part seulement tant que
les fichiers du dépôt font ensemble 1 Tio ou moins. Quand un dossier n’a aucun fichier, rien de lui ne part. Seul l’observateur qui
contrôle peut déposer des fichiers, et seulement quand l’utilisateur distant laisse passer les fichiers.

- **Le pointeur suit votre main.** Pendant que vous faites glisser, le pointeur de l’ordinateur distant bouge avec le vôtre. Près de votre pointeur, une étiquette
  dit où vont les fichiers :
  - **Copier vers** et un nom : le dossier de la fenêtre de l’Explorateur, ou le bureau, sous le pointeur.
  - **Copier vers Téléchargements** : le dossier Téléchargements de l’ordinateur distant.
  - **Copier vers Téléchargements** et un nom de programme entre parenthèses, puis **n’accepte pas le dépôt** : un programme est sous le pointeur, et les fichiers vont dans Téléchargements.
  - Aucune étiquette : rien ne peut y être déposé.
- **Où arrivent les fichiers.** Sous Windows, les fichiers vont dans le dossier sous le pointeur quand vous les déposez. Dans tous les autres cas, ils
  vont dans le dossier Téléchargements. Un fichier ne remplace jamais un autre fichier : le nouveau reçoit un nom comme `report (2).txt`.

**Depuis l’ordinateur distant.** La page enregistre ce que l’ordinateur distant envoie de l’une de ces deux manières :

- **Avec un dossier de réception.** Dans le menu ⋯, appuyez sur **Dossier de réception : aucun** et choisissez un dossier de votre appareil, une seule fois. La page
  conserve le dossier, et l’élément du menu montre son nom. La page écrit ensuite chaque fichier dans le dossier morceau par morceau, et n’en garde aucune
  copie en mémoire : un gros fichier ne pose donc aucun problème. Un dossier de l’ordinateur distant garde ses dossiers. Un nom déjà utilisé
  reçoit un numéro : `report (2).txt`. Un transfert qui échoue ou que vous annulez ne laisse aucune partie du fichier.
  Quand vous vous reconnectez, le navigateur peut vous demander d’autoriser l’écriture dans le dossier. L’élément dit alors **(appuyez pour autoriser)**.
  La page le demande à votre premier appui ou à votre première touche dans la page, ou appuyez sur l’élément.
- **Sans dossier de réception.** La page rassemble le fichier en mémoire et le navigateur le télécharge. **Enregistrer ici** demande un dossier
  à chaque fois.

La page n’enregistre un fichier de l’ordinateur distant que si vous avez demandé des fichiers : avec un bouton, dans le panneau de fichiers, avec un collage, ou quand
**Attraper des fichiers** est activé. Un fichier qui arrive sans demande est écarté. Un fichier qui a plus d’octets que l’ordinateur distant n’en a annoncé échoue,
et les autres fichiers continuent.

La page nettoie chaque nom que l’ordinateur distant envoie avant d’enregistrer le fichier, avec un dossier de réception ou sans : elle retire `\`, `:`, les caractères
de contrôle, les caractères qui retournent le texte et les caractères sans largeur, raccourcit un nom à 240 caractères, et refuse `.` et `..` dans un chemin ainsi
qu’un chemin de plus de 32 dossiers de profondeur.

**Groupes de fichiers.** Les fichiers d’un même dépôt, d’un même collage ou d’un même dossier partent en groupe. Ils partent l’un après l’autre, et la page
n’attend pas la réponse à chaque fichier. Jusqu’à 64 fichiers et 64 Mio attendent une réponse en même temps. L’ordinateur distant répond dans
l’ordre des fichiers. Un fichier qui échoue n’échoue que lui-même, et les autres fichiers continuent.

Pendant qu’un groupe part, la ligne de la barre dit **Fichier 3 sur 12** avec le nom et le pourcentage. Elle montre aussi la taille du groupe
et le nombre de fichiers en échec. Après 2 secondes, elle montre aussi la vitesse et le temps restant. Quand rien ne bouge pendant 10
secondes, la ligne le dit. À la fin, la ligne dit par exemple **11 fichiers enregistrés, 1 en échec :** et donne le nom et la raison des
premiers fichiers en échec (trois au plus). **Annuler** dans la barre arrête le groupe et supprime le fichier à moitié écrit.

Un transfert ne peut pas démarrer pendant qu’un autre est en cours. La page refuse alors un dépôt, et la barre dit **Patientez : un fichier est en cours de transfert.** Un
dossier que l’ordinateur distant envoie arrive aussi en groupe. Le groupe se termine quand le programme dit qu’il a envoyé le dernier fichier.

<a id="the-file-panel"></a>

### Le panneau de fichiers

Le panneau de fichiers est un tiroir à gauche de la page. Il montre les disques et les dossiers de l’ordinateur distant comme le fait un gestionnaire de fichiers.
Vous y ouvrez un dossier, et les fichiers que vous déposez vont exactement dans ce dossier. Rien n’est deviné d’après ce qui se trouve sous le
pointeur sur l’écran.

Le bouton 📁, ou **Fichiers** dans le menu ⋯, ouvre le panneau. Le bouton n’apparaît que lorsque l’utilisateur distant a activé **Browse**
(voir [Paramètres du programme](#settings-of-the-program)), que les fichiers sont autorisés, et que vous contrôlez l’ordinateur. Appuyez sur le
bouton **×** ou sur **Esc** pour fermer le panneau. Le panneau reste ouvert ou fermé jusqu’à la fin de la session. Sur une page étroite, le panneau prend toute la largeur.
Tant que le panneau a le focus, vos touches vont au panneau et non à l’ordinateur distant. Appuyez sur l’écran pour envoyer de nouveau les touches à l’ordinateur.

- **Le premier niveau.** Le panneau montre les raccourcis (Bureau, Téléchargements, Documents, Images) et les disques. Un disque montre son
  nom, et une barre avec son espace libre et total.
- **Se déplacer.** Appuyez une fois sur un nom pour le sélectionner, et appuyez deux fois, ou appuyez sur **Enter**, pour ouvrir un dossier. **Backspace** ou le bouton ↑
  remonte d’un dossier, et ← revient en arrière. Le chemin au-dessus de la liste est une rangée de noms : appuyez sur l’un d’eux pour y aller. Appuyez sur la partie vide du chemin, ou sur **Ctrl+L**, pour saisir un chemin.
  Les touches fléchées, **Home**, **End**, **Page Up** et **Page Down** déplacent la sélection. Une lettre saute au nom suivant
  qui commence par elle. **Ctrl** et **Shift** sélectionnent plus d’un nom ; **Ctrl+A** sélectionne tout. ⟳ ou **F5** relit le dossier.
- **Les longs dossiers.** Le panneau demande 500 noms à la fois et demande la partie suivante quand vous faites défiler jusqu’à la fin.
- **Deux vues.** Le commutateur en haut à droite du panneau choisit la vue. **Vue compacte** montre une icône et un nom, en colonnes qui vont de haut en bas puis vers la droite, comme la vue Liste de l’Explorateur de fichiers. **Vue tableau** montre le nom, la taille et la date. La page retient votre choix.
- **Fichiers masqués.** Les fichiers masqués n’apparaissent que lorsque **Afficher les fichiers masqués** est activé. C’est désactivé au début.
- **Liens.** Un lien, une jonction ou un autre point d’analyse s’affiche avec sa propre icône. Le panneau ne l’ouvre jamais, et l’ordinateur
  distant ne le suit jamais.
- **Nouveau dossier.** **Nouveau dossier** demande un nom et crée le dossier dans le dossier ouvert. Un nom n’a qu’une partie : il ne contient ni `/` ni `\`.
- **Envoyer.** Déposez des fichiers et des dossiers sur un dossier de la liste : les fichiers vont dans ce dossier. Déposez-les sur la partie vide de la liste : ils vont dans le
  dossier ouvert. Le dossier sous votre main a un cadre, et une étiquette dit **Copier vers** et son nom. **Envoyer des fichiers** et
  **Envoyer un dossier** envoient dans le dossier ouvert. Un dossier part avec tous ses fichiers et ses dossiers, comme sur l’écran. Le premier niveau n’a
  pas de dossier ouvert : déposez sur un disque ou un raccourci. Le panneau montre chaque fichier pendant qu’il part. Quand le transfert se termine, la liste est relue.
  Quand l’ordinateur distant ne peut pas prendre les fichiers dans le dossier, le panneau le dit, et aucun fichier ne part.
- **Télécharger.** Sélectionnez des fichiers et des dossiers, et appuyez sur **Télécharger**, ou appuyez deux fois sur un fichier. L’ordinateur distant les envoie l’un après
  l’autre, et la page les enregistre comme elle enregistre les autres fichiers de l’ordinateur (voir [Les fichiers par glisser-déposer](#files-by-drag-and-drop)).
  La première fois, la page vous demande de choisir un dossier de réception. Un dossier de l’ordinateur distant arrive avec ses dossiers. Vous ne pouvez pas lancer un autre transfert pendant que des fichiers arrivent.
  Un disque et un lien ne peuvent pas être téléchargés.
  Vous pouvez aussi faire glisser les noms sélectionnés et les relâcher hors de la page, sur votre bureau ou dans une fenêtre de dossier. Cela fait la même chose que **Télécharger**.
  Le navigateur ne peut demander le dossier de réception que peu après un appui. Quand il ne le fait pas, la page dit d’appuyer sur **Télécharger**.
- **Modifications sur l’ordinateur distant.** Cette partie ne fonctionne que si l’utilisateur distant a activé **Browse** et **Change** (`--allow modify`).
  Une seconde rangée de boutons apparaît alors : **Renommer**, **Supprimer**, **Couper**, **Copier** et **Coller**. Ils agissent sur les noms sélectionnés. Le
  panneau fait une modification à la fois, et relit le dossier après chacune. La barre montre le résultat, par exemple **3 éléments supprimés**,
  ou **2 réussis, 1 échoués** avec le nom du premier élément qui a échoué et la raison. Un disque, un lien et un nom avec un caractère de remplacement
  ne peuvent pas être modifiés.
  - **Renommer (F2).** Le nom devient un champ, avec le nom sans son extension sélectionné. **Enter** accepte et **Esc** annule.
    Le panneau vérifie aussitôt le nouveau nom, avec les règles du système distant : ni `/` ni `\`, aucun caractère de contrôle, ni `.` ni `..`,
    255 caractères au plus. Sous Windows, il y a d’autres règles : aucun des caractères `<>:"|?*`, ni point ni espace à la fin, aucun nom de périphérique comme `CON`.
    Un nom qui existe déjà est refusé.
  - **Supprimer (Del).** Le panneau demande d’abord confirmation, avec le nombre et les premiers noms. **Annuler** a le focus. **Déplacer vers la corbeille** envoie les
    éléments dans la corbeille de l’utilisateur distant, qui peut les y restaurer. Rien n’est supprimé définitivement. Quand la corbeille ne peut pas prendre un élément,
    il reste, et le panneau le dit. Un téléphone n’a pas de corbeille : le panneau dit donc que les fichiers ne peuvent pas être supprimés depuis la page.
  - **Couper, Copier et Coller (Ctrl+X, Ctrl+C, Ctrl+V).** Les noms sont gardés dans la page, non dans le presse-papiers de votre appareil ni de l’ordinateur
    distant, et ils sont oubliés à la fin de la session. Un nom coupé s’affiche estompé. **Coller** place les éléments dans le dossier
    ouvert, ou dans le dossier que vous avez sélectionné, quand vous n’avez sélectionné qu’un seul dossier. Un dossier ne peut pas aller dans lui-même.
  - **Glisser.** Faites glisser un nom, ou les noms sélectionnés, sur un dossier de la liste ou sur un nom du chemin pour les y déplacer. Maintenez
    **Ctrl** pour copier. La cible a un cadre, et une étiquette dit **Déplacer** ou **Copier**. Ce n’est pas un dépôt de fichiers depuis votre appareil : celui-là envoie.
  - **Limites.** Le panneau envoie jusqu’à 256 noms à la fois. Un nom qui existe dans le dossier cible n’est jamais écrasé : cet élément échoue
    avec **existe déjà**. L’ordinateur distant ne modifie jamais certains endroits, comme la racine d’un disque, les dossiers du système et
    le dossier du programme lui-même. Le panneau dit qu’un tel élément est protégé.
- **En cas d’échec.** Le panneau le dit avec des mots : ce dossier n’existe pas, non autorisé par le système de l’ordinateur distant, ce n’est pas un dossier,
  le chemin est refusé, l’utilisateur distant ne l’a pas autorisé, l’ordinateur distant est occupé, ou il n’a pas répondu en 10 secondes.
  **Réessayer** demande de nouveau.

Un nom que l’ordinateur distant n’a pas pu prendre tel quel (des caractères de contrôle, ou plus de 255 caractères) s’affiche avec un
caractère de remplacement et une ligne qui le barre. Le panneau ne fait rien avec lui.

<a id="drawing-over-the-screen"></a>

### Dessiner sur l’écran

Pour montrer à l’utilisateur distant où appuyer ou quel champ remplir, dessinez sur l’écran distant au lieu de l’expliquer. Appuyez sur **✏️** dans la
barre. Quand le dessin est activé, votre souris ou votre doigt dessine, et l’ordinateur distant ne reçoit aucune saisie.

| Vous | L’utilisateur distant voit |
| --- | --- |
| Tracez une ligne | La ligne, par-dessus toutes les fenêtres, pendant que vous la tracez |
| Appuyez ou cliquez | Un cercle qui ondule à cet endroit, et qui dit « ici » |
| **➚ Flèche** activée, puis tracez | Une flèche de l’endroit où vous avez commencé à celui où vous avez relâché |
| **●** | Change la couleur : rouge, jaune, vert, bleu |

Chaque marque reste un instant et s’efface d’elle-même en 2,5 secondes environ. Les marques laissent passer la souris et le toucher : l’utilisateur
distant continue donc de travailler sous elles. Sur l’image, vous voyez les marques comme les voit l’utilisateur distant. Chaque observateur peut dessiner,
pas seulement celui qui contrôle.

Pour donner à l’utilisateur distant une valeur à saisir, utilisez le presse-papiers. Copiez la valeur sur votre appareil et appuyez sur **Ctrl+V** sur la page. Ensuite,
l’utilisateur distant colle la valeur dans le champ que la marque montre.

| Ordinateur distant | Les marques |
| --- | --- |
| Windows, macOS | Affichées par-dessus tout |
| Linux avec X11 | Affichées quand un compositeur s’exécute (GNOME, KDE et la plupart des bureaux en ont un) |
| Linux avec Wayland | Non affichées : Wayland ne laisse aucun programme placer une fenêtre par-dessus les autres |
| Android | Affichées par-dessus les autres applications après que l’utilisateur distant a autorisé **Display over other apps**.<br>L’application a un bouton pour cela |

### Plusieurs observateurs

Jusqu’à 8 appareils qui ont le jeton peuvent être connectés en même temps, et chaque appareil montre l’écran qu’il a choisi. Tous les
observateurs voient l’écran, et un seul observateur contrôle :

![Plusieurs observateurs : tous voient l’écran distant, et l’un d’eux contrôle](../viewers.svg)

La barre montre combien d’observateurs regardent et qui contrôle. Un observateur qui arrive contrôle aussitôt, et les autres observent. Un observateur qui
observe reprend le contrôle avec **Prendre le contrôle**. Le clavier, la souris, **Ajuster**, le microphone, le presse-papiers et les
fichiers n’arrivent à l’ordinateur distant que de l’observateur qui contrôle. L’ordinateur distant affiche qui arrive et qui part.

### Plusieurs ordinateurs à la fois

Une page peut se connecter à plusieurs ordinateurs distants en même temps, chacun dans son propre onglet, et vous les disposez comme vous voulez :

| Ce que vous faites | Ce qui se passe |
| --- | --- |
| **+** à droite des onglets | Le formulaire revient. Collez le code de connexion d’un autre ordinateur, et l’ordinateur s’ouvre dans son propre onglet à côté des autres.<br>**← Retour aux ordinateurs connectés** revient sans se connecter |
| Faites glisser un onglet vers un bord d’un autre ordinateur | L’écran se divise : les deux ordinateurs côte à côte, ou l’un au-dessus de l’autre.<br>Faites glisser d’autres onglets, et ils pavent la page en mosaïque. Vous pouvez déplacer les bordures entre eux |
| Faites glisser un onglet sur les onglets d’un autre groupe | L’onglet rejoint ce groupe |
| **▣** | Le groupe flotte au-dessus des autres, n’importe où sur la page, à n’importe quelle taille.<br>Appuyez de nouveau sur **▣** pour remettre le groupe parmi les autres |
| **⧉** | L’ordinateur s’ouvre dans sa propre fenêtre de navigateur. Placez la fenêtre sur un autre moniteur, ou à côté d’autres programmes.<br>Quand vous fermez la fenêtre, l’ordinateur revient comme onglet.<br>Si le navigateur bloque la fenêtre, il le dit : autorisez les fenêtres contextuelles pour la page |
| ✕ sur un onglet | Déconnecte cet ordinateur |

Un onglet montre le nom de son ordinateur, avec ⟳ tant que la connexion est perdue et que la page se reconnecte.

Seuls les ordinateurs que vous voyez envoient leur écran. Un ordinateur derrière l’onglet d’un autre ordinateur, ou sous le formulaire, ne
capture ni n’encode son écran, et sa connexion ne porte aucune vidéo. L’ordinateur reste connecté et montre aussitôt son écran
quand vous appuyez sur son onglet.

<a id="android"></a>

## Android

### Un téléphone comme ordinateur distant

L’application `AdHocRemoteDesk.apk` de la version publiée est pour un téléphone ou une tablette sous Android 10 ou ultérieur. Elle montre l’écran du téléphone sur
la même page que celle que vous utilisez pour un ordinateur.

1. **Sur le téléphone**, installez `AdHocRemoteDesk.apk`. Android demande une fois d’autoriser les applications de cette source.
2. **Sur le téléphone**, ouvrez AdHoc RemoteDesk et choisissez l’une des quatre méthodes, comme sur un ordinateur.
3. **Sur le téléphone**, appuyez sur **Show this screen**.
4. **Sur le téléphone**, Android demande s’il faut afficher l’écran. Choisissez **l’écran entier** (et non une seule application), puis appuyez sur **Start**.
   AdHoc RemoteDesk demande à Android l’écran entier.
5. **Sur le téléphone**, envoyez le code de connexion à la personne qui se connecte. L’application met aussitôt le code de connexion dans le presse-papiers du téléphone,
   marqué comme sensible : Android 13 et les versions suivantes ne l’affichent pas dans l’aperçu du presse-papiers. Quand rien d’autre n’est copié,
   l’application retire le code de connexion du presse-papiers après 60 secondes. **Share** sous le code de connexion l’envoie à une messagerie.

Avec la méthode ③, le téléphone est prêt pour vous aussitôt. Avec la méthode ④, il attend la réponse de la page : collez la réponse dans l’application.
**Details** ouvre ce que l’application dit de chaque étape.

Tant que le téléphone affiche son écran, une notification le dit. **Stop** dans la notification ou dans l’application arrête l’affichage.

L’application conserve son jeton, comme le fait le programme : le jeton du code de connexion ne change donc pas d’un démarrage à l’autre. Pour bloquer
les codes que vous avez donnés, appuyez sur **🔑 New token: the lines given before let nobody in** sous **Show this screen**. L’application affiche le nouveau code de connexion au démarrage suivant.

Ce que fait le téléphone dans cette version :

| Quoi | Comment |
| --- | --- |
| L’écran | Le matériel du téléphone l’encode, à la taille que l’encodeur accepte.<br>Quand le téléphone pivote, l’image sur la page pivote aussi |
| Le son | Le son que les applications jouent, si elles laissent Android le capturer : musique, vidéo, jeux.<br>Les appels, jamais.<br>Pour le son, Android demande l’autorisation du microphone |
| Vos doigts et la souris | Appuis, balayages, glissements, appui long, deux doigts. Le téléphone les reçoit tels que vous les faites, et non après.<br>Le bouton gauche de la souris est un doigt, le bouton droit est **Back**, le bouton du milieu est **Home**.<br>La molette fait défiler |
| Les boutons du téléphone | **◁ ○ □** dans la barre de la page : Retour, Accueil, Applications récentes.<br>**Esc** est aussi Retour |
| Votre clavier | Ce que vous saisissez va dans le champ qui a le focus sur le téléphone, dans n’importe quelle langue, car la page envoie des caractères, non des touches.<br>À partir d’Android 13, Enter, Backspace, Delete, les flèches, Home et End fonctionnent dans le champ.<br>Avant Android 13, seuls Enter, Backspace et Delete fonctionnent (Enter à partir d’Android 11) |
| Votre microphone | Appuyez sur **Micro** sur la page, et le téléphone joue votre voix sur son haut-parleur.<br>L’application garde son propre son hors du son qu’elle envoie : votre voix ne vous revient donc pas |
| Texte et images depuis l’ordinateur | **Ctrl+V** sur la page les colle dans le champ qui a le focus sur le téléphone. Une image y entre si l’application du téléphone accepte les images (une messagerie le fait).<br>Si le téléphone ne vous laisse pas le contrôler, ils sont dans le presse-papiers du téléphone. Appuyez sur un champ, maintenez, puis appuyez sur **Paste** |
| Texte et images vers l’ordinateur | **Ctrl+C** ou **Ctrl+X** sur la page copie sur le téléphone, et la copie va aussitôt dans le presse-papiers de l’ordinateur.<br>L’utilisateur distant peut aussi les envoyer :<br>• du texte sélectionné dans n’importe quelle application : **To the computer** dans le menu de sélection<br>• du texte ou une image partagés vers AdHoc RemoteDesk, depuis la galerie aussi<br>• tout ce qui est copié : **Send the clipboard** dans la notification<br>Collez-les ensuite sur l’ordinateur |
| Fichiers depuis l’ordinateur | Ils vont dans le dossier de l’application : `Android/data/org.unirail.adhoc.remotedesk/files/Download` |
| Fichiers depuis le téléphone | Appuyez sur **Obtenir un fichier** sur la page. Le téléphone affiche son sélecteur de fichiers, l’utilisateur distant choisit le fichier, et la page l’enregistre.<br>Seul l’observateur qui contrôle peut le demander. Le téléphone affiche au plus 2 sélecteurs à la fois, pour tous les observateurs ensemble |

Android ne laisse une application lire le presse-papiers que lorsque l’application est au premier plan. Pour cette raison, le téléphone n’envoie pas son presse-papiers de
lui-même : le texte ne part que lorsque quelqu’un l’envoie.

Pour le contrôle depuis la page et pour les marques, l’utilisateur distant doit autoriser deux permissions, une seule fois (voir
[Ce qu’il faut autoriser sur le téléphone](#what-to-allow-on-the-phone)). Jusque-là, le téléphone ne fait que montrer son écran, et la barre de la page dit
**✋ Le téléphone ne vous laisse pas encore le contrôler**. Le message disparaît dès que l’utilisateur distant active le contrôle.

Tant qu’AdHoc RemoteDesk affiche l’écran, l’écran du téléphone reste allumé, car Android arrête l’affichage quand le téléphone se verrouille. Si le
téléphone se verrouille quand même, ou si quelqu’un arrête l’affichage depuis la barre du système, le téléphone le dit dans une notification. Ouvrez alors
AdHoc RemoteDesk et affichez de nouveau l’écran.

**L’économie de batterie** est un réglage de l’application : **Off**, **Auto** ou **On**. Par défaut, c’est **Auto**. Quand l’économie est activée, le téléphone
envoie une image plus petite à 30 images par seconde au plus, et un écran qui ne change pas est renvoyé après 1,5 seconde, et non
après 0,25 seconde. Le prix à payer est un peu plus de délai quand l’écran se met à changer. **Auto** active l’économie quand la batterie est à
20 % ou moins, ou quand Battery Saver est activé, et la désactive pendant que le téléphone charge. **On** garde l’économie activée aussi pendant que le téléphone
charge. Sous 10 % et sans charge, le téléphone envoie 15 images par seconde au plus. L’application montre l’état, et l’icône en forme de feuille dans
la barre de la page le montre à l’observateur. Quand la page est masquée, le téléphone arrête l’encodeur et l’écran ne l’alimente pas.

<a id="what-to-allow-on-the-phone"></a>

### Ce qu’il faut autoriser sur le téléphone

L’application a besoin de ces permissions :

| Quoi | Pourquoi | Quand |
| --- | --- | --- |
| L’affichage de l’écran | L’image.<br>Dans la fenêtre d’Android, choisissez **l’écran entier** (et non une seule application), puis **Start** | À chaque démarrage, car Android le demande à chaque fois |
| Microphone, notifications | Le son que jouent les applications (Android l’accorde comme la permission du microphone).<br>La notification disant que l’écran est affiché | Une seule fois, au premier démarrage |
| Affichage par-dessus les autres applications | Les marques que l’observateur dessine | Une seule fois. Dans l’application, **Allow** à côté de **Marks over the screen** ouvre la page d’Android. Activez-y AdHoc RemoteDesk |
| Accessibilité : **AdHoc RemoteDesk: control from the page** | Appuis, balayages, boutons du téléphone, saisie | Une seule fois, avec les étapes ci-dessous |
| Accès à tous les fichiers | Les dossiers de tout le stockage dans le panneau de fichiers de la page. Seulement quand **Files in the page** est activé | Une seule fois. Dans l’application, **Allow** à côté de **All files of the phone** ouvre la page d’Android. Activez-y AdHoc RemoteDesk |

L’application montre ce qui n’est pas encore autorisé sous **Finish the setup, once**, et masque cette section quand tout est autorisé. Certains
téléphones, dont ceux de Xiaomi, désactivent le contrôle quand une nouvelle version de l’application est installée. La ligne réapparaît alors : activez le
contrôle comme la première fois.

L’application a deux commutateurs pour le panneau de fichiers de la page. Les deux sont désactivés au début.

| Commutateur | Ce que l’observateur peut faire quand il est activé |
| --- | --- |
| **Files in the page** | L’observateur qui contrôle le téléphone voit ses dossiers, en prend des fichiers et y dépose des fichiers (l’option `--allow browse`). L’application demande alors **All files access** |
| **Change files in the page** | L’observateur peut aussi renommer, déplacer et copier des fichiers et des dossiers (l’option `--allow modify`). Le commutateur ne fonctionne que lorsque **Files in the page** est activé. Quand vous désactivez **Files in the page**, ce commutateur se désactive aussi |

L’application ne peut pas supprimer sur le téléphone, car un téléphone n’a pas de corbeille qu’un programme puisse utiliser, et le programme ne supprime que vers une corbeille. Quand l’observateur demande de supprimer un fichier, le téléphone le garde et la page dit que le fichier n’a pas pu aller dans la corbeille.

Android ne laisse une application contrôler d’autres applications que comme service d’accessibilité. Chaque fabricant de téléphone met la liste de ces services à un
endroit différent. Pour activer le contrôle, l’utilisateur distant fait ces étapes sur le téléphone :

1. Dans AdHoc RemoteDesk, appuyez sur **Turn on** à côté de **Control from the page**. Android ouvre **Accessibility**.
2. Faites défiler **Accessibility** jusqu’à la fin, jusqu’à la liste des services des applications installées. Sur un téléphone Xiaomi, cette liste est
   **Downloaded apps** sous **Permissions** :

 ![Les paramètres d’accessibilité d’un téléphone Xiaomi, avec Downloaded apps à la fin](../android/accessibility.png)

3. Appuyez sur **AdHoc RemoteDesk: control from the page**. Activez **Use AdHoc RemoteDesk: control from the page**, et autorisez-le dans
   la fenêtre qui s’ouvre. Le commutateur est alors activé :

 ![Le service de contrôle d’AdHoc RemoteDesk avec son commutateur activé](../android/control-on.png)

   Vous n’avez pas besoin du commutateur de raccourci en dessous. Ce commutateur ne fait que placer un bouton d’accessibilité à l’écran.

4. Si le commutateur est grisé et qu’Android dit que le réglage est restreint, autorisez d’abord les réglages restreints pour l’application. Android
   en a besoin pour une application installée depuis un fichier. Ouvrez **Settings → Apps → AdHoc RemoteDesk**, appuyez sur **⋮** en haut à droite, appuyez sur
   **Allow restricted settings**, et revenez à l’étape 1.

Si la liste des services n’est pas là où l’étape 2 le dit, cherchez-la selon le fabricant du téléphone :

<details>
<summary>Où chaque fabricant de téléphone met la liste des services</summary>

| Téléphone | La liste des services dans Accessibility |
| --- | --- |
| Xiaomi, Redmi, POCO (HyperOS, MIUI) | Onglet **General**, à la fin : **Permissions → Downloaded apps** |
| Google Pixel, Motorola, Nokia : Android tel que Google le fait | **Downloaded apps** (Android 12 et avant : **Installed services**) |
| Samsung (One UI) | **Installed apps** |
| OnePlus, OPPO, realme (OxygenOS, ColorOS) | **Downloaded apps** |
| vivo (OriginOS, Funtouch OS) | **Installed services** |
| Honor, Huawei (MagicOS, EMUI) | **Installed services** |

Le chemin de Xiaomi est celui de HyperOS sur Android 16. Les autres noms sont ceux que chaque système affiche, et une nouvelle version d’un
système peut les déplacer.

</details>

Si vous ne trouvez toujours pas un réglage, utilisez la recherche de **Settings** (la loupe en haut) avec ces mots :

| Pour trouver | Les mots à chercher |
| --- | --- |
| Le service lui-même | AdHoc RemoteDesk |
| La liste des services | Downloaded apps, Installed services, Installed apps |
| Le commutateur grisé | Allow restricted settings |
| Les marques | Display over other apps |

Ou appuyez sur **How on this phone?** sous la ligne dans l’application. Le navigateur du téléphone cherche alors sur le web comment faire, avec le
fabricant du téléphone et la version d’Android dans les mots de la recherche.

<a id="a-phone-as-your-device"></a>

### Un téléphone comme votre appareil

La page fonctionne dans Chrome sur un téléphone ou une tablette comme sur un ordinateur. Téléchargez `AdHocRemoteDesk.html` de la version publiée sur le
téléphone, ouvrez-le dans Chrome, et collez le code de connexion de l’ordinateur distant. Vos doigts fonctionnent alors ainsi :

| Sur votre téléphone | Sur l’ordinateur distant |
|:--|:--|
| Appui, glissement, appui long | Toucher sous Windows et sous Linux avec Wayland.<br>La souris sous macOS et sous Linux avec X11 |
| Appui, puis aussitôt toucher et maintenir au même endroit | Le bouton droit de la souris à cet endroit : le menu de ce que l’appui a sélectionné |
| Deux doigts qui se déplacent ensemble | Quand la vue est zoomée ou en 1:1, ils déplacent la vue sur votre téléphone.<br>Quand tout l’écran est visible, ils font défiler l’ordinateur distant |
| Deux doigts qui s’écartent ou se rapprochent | Ils zooment la vue sur votre téléphone, non sur l’ordinateur distant |
| Un doigt au bord, quand la vue est en 1:1 ou zoomée | La vue se déplace dans ce sens |
| Appuyez sur le champ, sur ⌨ dans la barre, puis saisissez | Le clavier du téléphone apparaît et saisit le texte là où l’ordinateur distant a son curseur. ⌨ de nouveau masque le clavier.<br>L’écran distant monte avec le clavier et garde sa taille : le champ sur lequel vous avez appuyé reste donc au-dessus du clavier.<br>Un appui sur l’écran n’ouvre pas le clavier |
| ✏️, puis un doigt | Dessine sur l’écran de l’ordinateur distant |
| ⌘ dans la barre | Affiche, sous la barre, une rangée des touches qu’un téléphone n’a pas : Ctrl, Alt, Shift, Win, Ctrl+Alt+Del, Esc, Tab, Del, les flèches, Home, End, PgUp, PgDn, F1-F12, PrtSc |

La barre s’adapte à l’écran étroit. Les fichiers et le plein écran sont dans son menu ⋯. La poignée de la barre masque la barre : l’écran
distant remplit alors tout l’écran du téléphone.

Dans la rangée de touches, Ctrl, Alt, Shift et Win restent enfoncées jusqu’à la touche suivante. Appuyez sur **Ctrl**, puis sur **C** sur le clavier du téléphone, et
l’ordinateur distant reçoit Ctrl+C. Appuyez de nouveau sur une touche maintenue pour la relâcher. La rangée défile latéralement pour les touches après F1.

<a id="options-of-the-program"></a>
<a id="program-options"></a>

## Options du programme

Quand vous démarrez le programme sans options (par un double-clic), il demande dans sa fenêtre ce dont il a besoin. Il conserve vos réponses dans
`adhoc-remotedesk.settings` à côté de lui. Avec des options, le programme ne demande rien : vous pouvez donc le démarrer depuis une console, un script ou un
service.

| Option | Valeur par défaut | Ce qu’elle fait |
|:--|:--|:--|
| `--listen <address:port>` | `0.0.0.0:8765` | L’endroit où le programme attend la page avec les méthodes ① et ② |
| `--token <token>` | la variable `RDP_TOKEN`, sinon le jeton de `adhoc-remotedesk.settings` | Le jeton que la page doit donner.<br>Si `adhoc-remotedesk.settings` n’a pas de jeton, le programme en crée un et l’y conserve |
| `--key <file>` | `host.key` à côté du programme | La clé de l’ordinateur distant. La page reconnaît l’ordinateur par cette clé |
| `--software` | | Windows : le processeur encode la vidéo, même quand la carte graphique le peut. La vidéo est alors en H.264.<br>Un écran de plus de 4096 pixels de côté est alors envoyé à la moitié de sa taille |
| `--gdi` | | Windows : le programme copie l’écran avec GDI, et non avec la duplication de DXGI, et le processeur encode la vidéo, comme avec `--software`. Il le fait de lui-même quand la duplication ne démarre pas (une machine virtuelle sans carte graphique, une session à distance, un pilote qui ne l’a pas).<br>GDI est plus lent : un écran de 4K ou plus donne moins d’images par seconde. La variable `RDP_GDI=1` fait la même chose |
| `--relay <the line of the relay>` | port `40000` | Méthode ③ : le programme rejoint la page par ce relais avec AdHoc Relay.<br>Donnez le code du relais entre guillemets, tel que la page d’AdHoc Relay sur le routeur le copie.<br>La forme du code est sous le tableau |
| `--relay-password <16 characters>` | la variable `RDP_RELAY_PASSWORD` | Le mot de passe ou la clé du relais, quand le code `--relay` n’en a pas |
| `--forward <port>` ou `--forward <address:port>` | | Seulement avec `--relay`.<br>Le relais mène à ce port de l’ordinateur distant, comme `3389` (Bureau à distance de Windows), ou à une adresse:port dans son réseau. Il ne mène pas à AdHoc RemoteDesk.<br>Voir [Le relais pour d’autres serveurs](#relay) |
| `--direct` | | Méthode ④.<br>Le programme demande d’abord au routeur d’ouvrir le port `--listen` vers cet ordinateur, pour un seul code.<br>Si le routeur ne l’ouvre pas, le programme rejoint la page par WebRTC, et vous collez le code de la page dans la fenêtre du programme.<br>Pendant tout ce temps, le programme attend aussi à `--listen` les méthodes ① et ②.<br>Vous ne pouvez pas l’utiliser avec `--relay` |
| `--deny <what>` | | Ce que les observateurs ne peuvent pas faire, séparé par des virgules : `input`, `clipboard`, `files`, `sound`, `microphone`, `privacy`, `restart`.<br>Par exemple, `--deny files,restart` |
| `--allow <what>` | | Ce que les observateurs ne peuvent faire que si vous l’autorisez, séparé par des virgules. Les noms sont `browse` et `modify`.<br>`browse` : un observateur qui contrôle l’ordinateur peut lister ses disques et ses dossiers, créer un dossier, en prendre un fichier ou un dossier, et choisir le dossier pour les fichiers qu’il envoie. Il a besoin de `files` : `--deny files` l’arrête donc.<br>`modify` : l’observateur peut aussi renommer, déplacer, copier et supprimer (vers la corbeille) ce qu’il voit. Il a besoin de `browse`.<br>Le programme le fait avec les droits de l’utilisateur à la console.<br>Par exemple, `--allow browse,modify` |
| `--lang <code>` | la langue que vous avez choisie dans le menu, sinon la langue du système | La langue des textes du programme : `en`, `zh-CN`, `zh-TW`, `ja`, `ko`, `de`, `fr`, `es`, `pt` ou `it`.<br>`--lang auto` prend la langue du système, et non celle que vous avez choisie dans le menu.<br>Le menu fait la même chose avec **6**, et garde le choix. Les lignes de l’activité des fichiers restent en anglais |
| `--install`, `--uninstall` | | Windows, en tant qu’administrateur : crée le service qui démarre le programme avec Windows, ou le retire. Le service prend les paramètres de `adhoc-remotedesk.settings` à côté du programme. Le menu fait la même chose avec **5**, puis **8** ([Démarrer avec Windows](#start-with-windows)) |

Le code `--relay` :

- Avant le premier 👉 se trouve le mot de passe du relais, ou la clé d’un port fixe ou d’un utilisateur.
- Après `:` se trouve le port de requêtes du relais, quand ce n’est pas 40000.
- Vous pouvez omettre le 👉 final.
- Si l’adresse du relais change, le code a 🌐 à la place du premier 👉, et le programme lit l’adresse du relais :
  - Chaque partie entre deux 🌐 est une clé de lecture, 👉, le relais où le programme lit l’adresse, `:` et le port de ce relais.
  - Après le dernier 🌐 se trouve le port de requêtes du relais par lequel vous vous connectez.
- Vous pouvez saisir 👉 sous la forme `>` et 🌐 sous la forme `@`.

Exemples :

```text
adhoc-remotedesk --token MySecretToken2026          a token of your own, not the kept one
adhoc-remotedesk --listen 192.168.1.20:9000         only in the local network, on port 9000
adhoc-remotedesk --relay 'Tr7kQ2xZp4Lm9sWd👉router.example.org:20000👉'                      a relay whose port of requests is 20000
adhoc-remotedesk --relay 'Fx2pL8wNq7Rk3mZa👉router.example.org:40000👉'                      the key of a fixed port of it: the same line at every start
adhoc-remotedesk --relay 'Tr7kQ2xZp4Lm9sWd🌐Rk8mP2qLx3Vb7NtY👉198.51.100.9:40000🌐40000👉'  its address changes: read at 198.51.100.9
```

<a id="safety"></a>

## Sécurité

**Le jeton**

- Seul celui qui a le jeton entre.
- Après 5 jetons incorrects de suite venant d’une adresse, l’ordinateur distant ne laisse plus entrer cette adresse pendant une minute. Un bon jeton efface le compte de
  son adresse. Le compte d’une adresse repart de zéro après 10 minutes sans jeton incorrect. Une adresse IPv6 compte par ses 64 premiers bits (son réseau /64), car un
  ordinateur peut utiliser toute adresse de ce réseau.
- Les pages qui rejoignent le programme par WebRTC (méthode ④ avec deux codes, et méthode ③ après le passage de la session au chemin direct) viennent de l’adresse
  du programme lui-même, et partagent donc un seul compte. La limite de connexions d’une même adresse ne s’applique pas à elles.
- Tant que les jetons incorrects de la dernière minute, de toutes les adresses ensemble, sont au nombre de 200 ou plus, l’ordinateur distant ne laisse entrer personne.
- Le programme accepte au plus 64 connexions à la fois, dont 16 d’une même adresse, et 40 nouvelles connexions d’une même adresse en 10 secondes. Il ferme une connexion
  qui ne s’est pas identifiée après 45 secondes.
- Le programme crée le jeton à son premier démarrage et le conserve : le code de connexion ne change donc pas. `--token` donne un autre jeton.
- `adhoc-remotedesk.settings` à côté du programme conserve le jeton en texte clair. Sous Linux et macOS, le programme crée ce fichier, et le fichier de la clé, pour son
  propriétaire seul. Avec le service sous Windows, seuls le système et les administrateurs peuvent les lire. Dans les autres cas, celui qui peut lire le dossier du
  programme peut lire le jeton.
- Pour bloquer tous les codes donnés avant, appuyez sur **5**, puis sur **9** ([New token](#new-token)).
- Les codes de connexion avec le jeton passent par le presse-papiers. Un historique du presse-papiers (sous Windows, **Win+V**) ou un presse-papiers partagé entre
  appareils les conserve. L’application du téléphone marque le code de connexion comme sensible et le retire après 60 secondes.
- La page conserve [vos ordinateurs](#your-computers) dans son navigateur, avec leurs codes de connexion et leurs jetons. Celui qui utilise ce navigateur peut
  se connecter à eux tant que le programme qui s’y trouve s’exécute avec le même jeton.
- ✕ à côté d’un ordinateur dans la liste fait oublier cet ordinateur à la page.

**La clé**

- La page vérifie la clé de l’ordinateur distant.
- Si une clé différente répond à une adresse que la page connaît, la page la refuse, car quelqu’un d’autre peut y répondre.

**Le chiffrement**

- Tout ce qui passe entre votre appareil et l’ordinateur distant est chiffré avec [Noise](https://noiseprotocol.org/).
- Les routeurs sur le chemin et le relais font passer les données sans les lire.

**Le relais**

- `adhoc-remotedesk.settings` à côté du programme conserve le mot de passe du relais en texte clair, séparément de l’adresse du relais.
- Ce fichier a la protection dite plus haut pour le jeton : celui qui peut le lire peut lire ce mot de passe.
- Le mot de passe ou la clé du relais ne voyage jamais sur le réseau. Le programme désigne le mot de passe ou la clé par son id et signe avec.
- Le programme n’accepte que les réponses que la clé a signées.
- Le relais ne donne le port de rencontre qu’à l’id du programme : 8 octets aléatoires, nouveaux à chaque démarrage.
- Le relais ne donne un port fixe qu’à sa clé.
- Seule l’adresse depuis laquelle le programme a envoyé sa requête peut ouvrir le port de rencontre.
- Celui qui atteint le port de rencontre a encore besoin du jeton.
- Avec `--forward`, le relais mène directement au serveur désigné. Celui qui appelle le port de rencontre atteint ce serveur, sans
  jeton d’AdHoc RemoteDesk.
- La propre connexion de ce serveur est alors sa seule protection. Voir [Le relais pour d’autres serveurs](#relay).

> [!WARNING]
> Donnez au serveur derrière `--forward` une connexion difficile à deviner, car des gens essaieront de la deviner. Pour Bureau à distance de Windows,
> utilisez un long mot de passe qui lui est propre, de 16 caractères ou plus.

**Méthode ④**

- Avec un seul code, le routeur ouvre le port du programme à Internet tant que le programme s’exécute, comme avec la méthode ②.
- Seul celui qui a le jeton entre alors, et le port se ferme quand le programme s’arrête.
- Avec deux codes, la réponse du programme porte le jeton, et la réponse ne va qu’à la personne qui a envoyé le code.
- Les serveurs STUN apprennent les adresses des deux côtés et rien de plus.
- Les données vont directement entre les deux côtés, chiffrées deux fois : par DTLS, et par Noise à l’intérieur.

**Le téléphone**

- L’application ne contrôle le téléphone que tant qu’il affiche son écran, et seulement pour l’observateur qui a le jeton.
- Le service d’accessibilité de l’application ne fait rien d’autre.
- L’utilisateur distant peut désactiver le service à tout moment dans les paramètres du téléphone.
- L’application met le code de connexion, qui contient le jeton, dans le presse-papiers marqué comme sensible, et le retire après 60 secondes quand il y est encore.
- Seule l’application elle-même peut faire envoyer au téléphone son presse-papiers à l’ordinateur. Aucune autre application ne le peut.
- L’application garde son propre son hors du son qu’elle envoie : le microphone de la page ne revient donc pas à la page.

**Ce que l’utilisateur distant décide**

- L’utilisateur distant choisit ce que les observateurs peuvent faire ([Paramètres du programme](#settings-of-the-program)). Le programme refuse ce qui
  est désactivé, quoi que demande une page.
- La confidentialité se désactive d’elle-même quand l’observateur qui l’a activée part, ou ne contrôle plus.
- Le panneau de fichiers est désactivé tant que l’utilisateur distant ne l’autorise pas (`--allow browse`, ou **0** dans les paramètres). Un observateur qui contrôle
  l’ordinateur peut alors lire et écrire partout où l’utilisateur à la console le peut, et nulle part ailleurs. Avec le service, le programme agit comme
  l’utilisateur connecté à la console. Si personne n’est connecté, le panneau refuse.
- Le panneau montre un lien (un lien symbolique, une jonction ou un autre point d’analyse) et n’y entre jamais. Le programme refuse un chemin
  qui passe par un lien.
- La modification de fichiers est désactivée tant que l’utilisateur distant ne l’autorise pas non plus (`--allow modify`, ou **m** dans les paramètres). Le programme
  n’écrase pas un fichier : un nom déjà présent fait échouer cet élément. Il ne modifie ni la racine d’un disque, ni les dossiers du système,
  ni le dossier du programme, ni ses fichiers de clé et de paramètres. Supprimer déplace l’élément vers la corbeille et ne le supprime jamais
  définitivement. Quand la corbeille ne peut pas prendre l’élément, l’élément reste.
- Le programme écrit chaque utilisation du panneau dans sa fenêtre comme une ligne avec l’heure : qui a listé quoi, qui a pris quoi, qui a choisi un
  dossier, qui a modifié quoi, et chaque refus ([File activity](#file-activity)).

**Le service de Windows**

- Le service exécute le programme comme le système : l’observateur atteint donc l’écran de connexion et les invites de Windows (UAC). Celui qui
  a le code de connexion et son jeton entre à tout moment, sans personne à l’ordinateur distant. Gardez le code de connexion privé.
- Le service garde une copie de `adhoc-remotedesk.settings` dans son dossier. Pour changer le jeton, appuyez sur **5**, puis sur **9**, et désactivez puis
  réactivez le service avec **8**. L’utilisateur distant vous envoie alors le nouveau code de connexion.
- Le service garde `host.key`, `adhoc-remotedesk.settings` et le fichier du code de connexion dans son dossier pour le système et les administrateurs seuls. Les autres
  utilisateurs de l’ordinateur ne peuvent pas les lire.
- **Demander les droits admin** relance le programme en administrateur. Le programme transmet le jeton et le mot de passe du relais au nouveau processus dans un fichier
  temporaire, que le nouveau processus lit puis supprime, et non sur la ligne de commande, que les autres programmes de l’ordinateur peuvent lire.
- **Ctrl+Alt+Del** utilise la bibliothèque `sas.dll` de Windows. Le programme la charge seulement depuis le dossier `System32`.
- Le service n’affiche aucune fenêtre : l’utilisateur distant ne voit aucune information sur qui se connecte, ni aucune ligne d’activité des fichiers. Son journal est `adhoc-remotedesk-service.log`, dans
  `C:\Program Files\AdHoc RemoteDesk`.
- Les fichiers collés depuis la page vont dans `C:\ProgramData\AdHoc RemoteDesk\pasted`, où chaque utilisateur de l’ordinateur peut les lire. Le
  programme y garde les deux derniers collages, et supprime les plus anciens.

<a id="when-something-goes-wrong"></a>

## En cas de problème

Si le programme plante sous Windows, sa fenêtre montre ce qui n’a pas fonctionné et reste ouverte jusqu’à ce que vous appuyiez sur **Enter**. Le programme
écrit aussi le rapport dans `adhoc-remotedesk-crash.log` à côté du programme, ou dans `%TEMP%` s’il ne peut pas écrire à côté de lui. Le rapport
montre :

- ce qui a échoué,
- la bibliothèque où cela a échoué,
- les appels qui y ont mené.

Si cette bibliothèque n’est pas dans le dossier du programme, elle appartient à Windows ou à un autre programme, comme un VPN ou un antivirus. Si
elle n’appartient pas à Windows, désactivez cet autre programme et démarrez de nouveau AdHoc RemoteDesk. Si la fenêtre dit que la bibliothèque
est un fournisseur en couches de Winsock (un LSP), désactiver l’autre programme n’aide pas. Suivez les étapes que la fenêtre donne.
Quand vous signalez un plantage, joignez le fichier journal.

Les tableaux ci-dessous listent ce que vous pouvez voir sur la page, dans la fenêtre du programme et sur un téléphone. La page affiche ses messages sous l’image,
à côté de ses parties, ou dans sa barre.

**Toute méthode**

| La page dit | Pourquoi | Que faire |
|:--|:--|:--|
| `L’ordinateur distant ne répond pas` | L’adresse n’atteint pas l’ordinateur distant, ou le programme ne s’y exécute pas | Vérifiez l’adresse et le port.<br>Depuis un autre réseau, utilisez la méthode ②, ③ ou ④ |
| `Refusé : jeton incorrect.` | Le jeton ne correspond pas | Copiez de nouveau le jeton.<br>Pour la méthode ③, copiez de nouveau le code de connexion entier |
| `Refusé : trop de jetons incorrects` | 5 jetons incorrects de suite depuis votre adresse, ou très nombreux jetons incorrects de toutes les adresses | Attendez une minute |
| `Refusé : l’ordinateur distant a déjà le maximum d’observateurs.` | 8 observateurs sont déjà connectés | Attendez qu’un observateur parte |
| `L’ordinateur distant répond avec une autre clé` | L’ordinateur distant a un nouveau fichier de clé, ou un autre ordinateur répond à cette adresse | Si la clé a changé volontairement, appuyez sur **Oublier la clé de cet ordinateur distant** |
| `Ce n’est pas un code de connexion de l’ordinateur distant : …` | Vous avez collé autre chose dans le champ sur la flèche | Collez le code de connexion entier que le programme a affiché, par exemple `192.168.1.20:8765/K7QM2XHP9RTA4WZD8CNE-24NDRCK9` |
| `Le jeton manque : …` | Le champ n’a que l’adresse, sans `/` ni jeton | Collez le code de connexion entier que le programme a affiché |

**Méthode ③**

| Ce que vous voyez | Pourquoi | Que faire |
|:--|:--|:--|
| La page n’entre pas, et le programme attend | Le code de connexion vient d’un démarrage précédent du programme.<br>Ou l’ordinateur distant s’est mis en veille pendant une minute ou plus, et le relais ne garde plus son port | L’utilisateur distant démarre de nouveau le programme et envoie le nouveau code de connexion.<br>L’utilisateur distant désactive la veille |
| Le programme dit `AdHoc Relay: no port of meeting from …` | Un mot de passe ou une clé incorrects.<br>Ou un port de requêtes incorrect (un code de port fixe avec son propre port dedans).<br>Ou le relais bloque l’adresse de l’ordinateur distant après des clés incorrectes | Copiez de nouveau le code du relais depuis la page d’AdHoc Relay sur le routeur, car son mot de passe ou son port peuvent changer.<br>Voir [AdHoc Relay](https://github.com/AdHoc-Protocol/AdHocRelay#when-something-goes-wrong) |
| Plusieurs reconnexions rapides, puis plus de connexion | AdHoc Relay bloque une adresse pendant 10 minutes après 5 connexions de moins de 20 secondes depuis la même adresse et le même port. Plusieurs reconnexions rapides de suite peuvent atteindre cette limite | Attendez 10 minutes.<br>Ou utilisez une autre voie |

**Méthode ④, sur la page**

| La page dit | Pourquoi | Que faire |
|:--|:--|:--|
| `Connexion directe : cet appareil et l’ordinateur distant ne se joindront pas directement` | Le réseau de votre appareil lui donne un nouveau port pour chaque adresse, comme le font les réseaux mobiles. Le routeur de l’ordinateur distant ne laisse entrer que ce qu’il a demandé.<br>La page le découvre quand elle crée son code, et le programme le découvre à son démarrage, avant la mise en relation | Utilisez la méthode ③.<br>Ou connectez votre appareil au Wi-Fi.<br>Ou redirigez un port vers l’ordinateur distant sur son routeur |
| `Connexion directe : l’ordinateur distant n’a répondu à aucune vérification` | Le routeur de l’ordinateur distant, ou un pare-feu sur l’ordinateur distant, ne laisse entrer rien que l’ordinateur distant n’ait demandé.<br>Au-dessus de ce message, le journal montre chaque adresse de l’ordinateur distant, les vérifications envoyées là et les vérifications répondues | Utilisez la méthode ③.<br>Ou redirigez un port vers l’ordinateur distant sur son routeur |
| `Connexion directe : les vérifications de l’ordinateur distant sont arrivées, aucune de ses réponses ne l’est` | Quelque chose entre votre appareil et l’ordinateur distant ne laisse passer le trafic que dans un seul sens | Utilisez la méthode ③ |
| `Connexion directe : les adresses se sont jointes, le canal chiffré ne s’est pas ouvert` | Le programme a abandonné cette mise en relation parce qu’elle a été arrêtée, que 15 minutes ont passé, ou que la réponse correspond à un code antérieur | Appuyez sur **Créer le code** et envoyez le nouveau code |
| `Cette réponse correspond à un code créé avant : …` | Une réponse (`rd1a.…`) est arrivée, mais cette page n’a pas créé de code, car quelqu’un a rechargé la page après qu’elle a créé le code | Appuyez sur **Créer le code** et envoyez le nouveau code |
| `La connexion directe est perdue : créez-en une nouvelle.` | La connexion de la méthode ④ s’est rompue | Appuyez sur **Créer le code** et envoyez le nouveau code |
| La ligne de statistiques de la page se termine par `pointeur et son : flux` | Le canal de datagrammes n’est pas ouvert. Le navigateur ne prend pas en charge les canaux de données WebRTC, ou la page et le programme ne sont pas de la même version | Utilisez un navigateur qui prend en charge les canaux de données WebRTC.<br>Utilisez la page que le programme fournit.<br>Rien n’est perdu : la session fonctionne sur le flux |

**Méthode ④, dans la fenêtre du programme**

| Ce que vous voyez | Pourquoi | Que faire |
|:--|:--|:--|
| Le programme dit `Not a line of the page` | Autre chose a été collé dans la fenêtre du programme | Collez le code entier de la page, `rd1o.…` |
| Le programme dit `None of the 11 public STUN servers answers` à son démarrage, ou `No public STUN server answered` à une mise en relation | L’ordinateur distant n’atteint aucun serveur STUN. Il n’a pas Internet, ou un pare-feu bloque UDP | Seule une page du même réseau peut alors rejoindre l’ordinateur distant.<br>Utilisez la méthode ① ou ③ |
| Le programme n’affiche aucun code à lui et demande aussitôt le code de la page | Le routeur ne parle pas UPnP, NAT-PMP ni PCP, ou les a désactivés.<br>Ou le routeur est derrière le NAT du fournisseur (CGNAT) ou derrière un autre routeur | Utilisez [deux codes](#way-4-two).<br>Ou activez UPnP dans les paramètres du routeur.<br>Ou utilisez la méthode ③ |
| Le programme dit `The router gave another port` | Le routeur a redémarré et a donné un nouveau port | Envoyez le nouveau code de connexion que le programme affiche |
| Le code de connexion d’Internet ne se connecte pas depuis le même réseau | Le routeur ne renvoie pas vers le réseau les connexions faites à sa propre adresse | Dans ce réseau, appuyez sur **1** sur la page.<br>Collez le code de connexion d’Internet avec l’adresse de l’ordinateur distant dans ce réseau et le port 8765 : voir [Un seul code](#way-4-one) |
| Le programme dit `The router of this computer is strict` à son démarrage | Le NAT du routeur donne un port différent pour chaque serveur | Une page à la maison ou dans un bureau rejoint l’ordinateur distant.<br>Un téléphone sur un réseau mobile a besoin de la méthode ③ |
| Le programme dit `The router of this computer lets in only what it asked for` à son démarrage | Le routeur abandonne le trafic d’une adresse et d’un port auxquels l’ordinateur distant n’a pas écrit. Des serveurs STUN ont répondu depuis une autre de leurs adresses, comme le programme l’avait demandé, et rien n’est passé | La même chose que dans la ligne précédente.<br>Une page à la maison ou dans un bureau rejoint l’ordinateur distant.<br>Un téléphone sur un réseau mobile a besoin de la méthode ③ |
| Le programme dit `This page will not meet this computer directly` | Le routeur est comme dans les deux lignes précédentes, et le réseau de la page lui donne un nouveau port pour chaque adresse | Utilisez la méthode ③, ou la page en Wi-Fi |

**La page**

| Ce que vous voyez | Pourquoi | Que faire |
|:--|:--|:--|
| La page ouverte depuis un site `https://` ne se connecte pas | Une telle page ne peut se connecter qu’à `wss://`, mais le programme parle `ws://` (il chiffre de lui-même) | Ouvrez la page depuis le disque ou depuis un site `http://` |
| La connexion échoue, et la page dit que la connexion est fermée | La page et le programme sont de versions différentes, et ils ne fonctionnent pas ensemble | Utilisez la page que le programme donne, car le programme sert sa propre page.<br>Une copie enregistrée du fichier de la page doit venir de la même version que le programme |
| Une faible fréquence d’images sur un grand écran | La carte graphique de l’ordinateur distant n’a pas d’encodeur vidéo | Activez **Ajuster** et réduisez votre fenêtre |

**Un téléphone**

| Ce que vous voyez | Pourquoi | Que faire |
|:--|:--|:--|
| `✋ Le téléphone ne vous laisse pas encore le contrôler` | Le contrôle est désactivé dans les paramètres d’accessibilité du téléphone.<br>Certains téléphones, dont ceux de Xiaomi, le désactivent quand une nouvelle version de l’application est installée | L’utilisateur distant l’active, voir [Ce qu’il faut autoriser sur le téléphone](#what-to-allow-on-the-phone) |
| Le commutateur de contrôle est grisé | Android restreint une application installée depuis un fichier | **Settings → Apps → AdHoc RemoteDesk → ⋮ → Allow restricted settings**, puis activez le commutateur |
| La page n’affiche plus l’écran du téléphone | Le téléphone s’est verrouillé, ou quelqu’un a arrêté l’affichage depuis la barre du système. La notification de l’application le dit | Ouvrez AdHoc RemoteDesk sur le téléphone et appuyez de nouveau sur **Show this screen** |
| Les marques ne s’affichent pas | **Display over other apps** est désactivé pour AdHoc RemoteDesk | Dans l’application, appuyez sur **Allow** à côté de **Marks over the screen** |
| Une image collée n’apparaît pas | L’application au premier plan n’accepte pas les images dans ce champ | Collez l’image dans une application qui accepte les images, par exemple une messagerie ou des notes |
| L’écran d’une application est noir sur la page | L’application cache son écran à la capture, par exemple une application de banque, de paiement ou de mots de passe | Rien n’aide, car Android ne laisse aucun programme voir cet écran |

<a id="limits"></a>

## Limites

**Ordinateurs**

- Sans le service, le programme ne peut pas atteindre l’écran de connexion, Ctrl+Alt+Del ni les confirmations de Windows (UAC), car il
  s’exécute dans la session de l’utilisateur distant. Avec le service ([Démarrer avec Windows](#start-with-windows)), il le peut.
- Le service n’existe que pour Windows. Sous Linux et macOS, le programme ne démarre pas de lui-même avec le système.
- La confidentialité n’existe que pour Windows 10, version 2004, et ultérieur.
- Le programme empêche l’ordinateur de se mettre en veille de lui-même tant qu’il s’exécute. Une mise en veille demandée à la main, ou un capot fermé, il ne peut pas l’empêcher :
  un ordinateur en veille ne laisse entrer personne, mais Wake-on-LAN peut le réveiller.
- Sous Linux, la carte graphique encode la vidéo quand son pilote offre VA-API. Sans VA-API, le processeur l’encode : un
  grand écran donne alors moins d’images par seconde. Windows fait de même quand la carte graphique n’a pas d’encodeur vidéo.
- Sous Windows, le programme désactive le mode QuickEdit de sa console tant qu’il s’exécute, et le réactive quand le programme se termine. Un clic ou une sélection à la
  souris dans la fenêtre n’arrête donc pas le programme.
- Sous Linux avec Wayland, **Ajuster** ne fait rien et les marques ne s’affichent pas.
- Sous Linux avec X11 et sous macOS, le toucher fonctionne comme la souris.
- Votre microphone joue par les haut-parleurs de l’ordinateur distant : les programmes de l’ordinateur distant ne l’entendent donc pas comme un
  microphone.
- Sous Linux, une image copiée sur l’ordinateur distant arrive à la page en moins d’une seconde, car le programme vérifie le presse-papiers
  à intervalles.

**Le panneau de fichiers : les changements**

- Une requête modifie 256 éléments au plus. Un observateur n’a qu’une modification à la fois, et une modification qui dure plus de 10 minutes est arrêtée.
- Une modification n’écrase jamais. Un déplacement ou une copie dans un dossier où le nom existe déjà échoue pour cet élément.
- Un dossier ne peut pas aller dans lui-même. Un lien, une jonction et un autre point d’analyse ne sont pas suivis : la copie d’un dossier qui en contient un
  échoue, et le programme supprime ce qu’il avait copié.
- Un déplacement d’un disque à un autre est une copie, une vérification du nombre et des octets, puis une suppression de la source vers la corbeille.
  Quand la corbeille refuse, le programme supprime la copie et la source reste.
- Sous Windows, Supprimer utilise la corbeille du disque de l’élément. L’élément doit être sur un disque fixe, son chemin doit être plus court
  que 259 caractères (les autres actions du panneau acceptent des chemins jusqu’à 4096 caractères, voir plus bas), la corbeille doit être activée, et l’élément doit tenir dans la corbeille. Après l’appel, le programme vérifie que l’élément a
  disparu et que la corbeille en a un enregistrement. Quand une vérification échoue, la réponse est un échec, et le programme ne supprime jamais définitivement.
  La vérification peut ne pas fonctionner quand le programme s’exécute comme service de Windows, car l’interpréteur de Windows ne prend pas en charge les services.
- Sous Linux, macOS et Android, un déplacement qui ne doit pas écraser vérifie d’abord le nom puis déplace : un fichier créé à ce moment
  par un autre programme peut donc être écrasé.
- Un téléphone n’a pas de corbeille : Supprimer n’y fonctionne donc pas.

**Téléphones**

- Le téléphone a besoin d’Android 10 ou ultérieur. Android demande l’autorisation d’afficher l’écran à chaque démarrage, et arrête l’affichage quand
  le téléphone se verrouille.
- L’écran de verrouillage et les écrans du système qui se cachent de l’accessibilité n’acceptent aucune saisie. Les applications qui cachent leur écran apparaissent en noir.
- Un téléphone n’a pas de pointeur qui survole : la souris ne bouge donc que tant que son bouton est enfoncé. Le clavier saisit du texte, non des touches.
- Les fichiers ne passent pas par le presse-papiers d’un téléphone qui est l’ordinateur distant : Android n’y a pas de liste de fichiers. Utilisez les boutons de
  fichiers.

**Partout**

- Le son prend environ 128 kbit/s tant que quelque chose joue, le microphone environ 32 kbit/s. Le silence n’est pas envoyé.
- Le presse-papiers porte du texte, des images (PNG, jusqu’à 16 Mo) et des fichiers.
- Wake-on-LAN a besoin d’un autre ordinateur du même réseau avec le programme en cours d’exécution, et de Wake-on-LAN activé pour la carte
  réseau de l’ordinateur à réveiller.
- Le dossier de réception et **Enregistrer ici** avec un dossier ne fonctionnent que dans Chrome et Edge sur un ordinateur. Ailleurs, les fichiers arrivent comme
  des téléchargements, un par un.
- L’étiquette près du pointeur, et le dépôt sur un dossier qui se trouve dessous, ont besoin d’un ordinateur distant sous Windows.

**Le panneau de fichiers : les listes, les noms et les transferts**

- Chaque réponse d’une liste a 500 entrées au plus, et moins quand les noms sont longs : les noms d’une réponse font environ 128 Kio au plus. L’observateur demande la
  partie suivante jusqu’à ce que la réponse dise qu’il n’y en a plus.
- Un dossier de plus de 50 000 entrées n’est pas listé. Une liste qui prend plus de 5 secondes s’arrête.
- Un observateur peut avoir 4 requêtes de liste dans le panneau en même temps, et tous les observateurs ensemble 32. Le programme répond aux autres par une réponse
  d’occupation, et le panneau dit **L’ordinateur distant est occupé. Réessayez dans un instant.**
- Un chemin a 4096 caractères au plus et 64 parties au plus. Un nom a 255 caractères au plus. Un chemin a `/` entre les parties.
  Sous Windows, il commence par une lettre de lecteur, comme `C:/`. Un nom avec `<>:"|?*`, un nom qui se termine par un point ou une espace, et un
  nom de périphérique (comme `CON` ou `NUL`) ne sont pas des noms de fichiers pour le panneau.
- Un nom avec un caractère de contrôle ou une marque de direction, et un nom de plus de 255 caractères, s’affiche avec la marque � à la place
  de chacun de ces caractères. Le panneau ne peut pas ouvrir ce fichier ou ce dossier.
- Un dossier pris dans le panneau, et les fichiers d’un collage depuis l’ordinateur distant, ont 100 000 fichiers au plus, et aucune limite d’octets : le disque de
  votre appareil dit quand il est plein. Un dossier de plus de fichiers est refusé, et un collage de plus de fichiers envoie les 100 000 premiers. Le panneau ne prend
  pas un disque entier. Un groupe de fichiers part en un seul transfert, et un second transfert ne peut pas démarrer avant la fin du premier.
- Un nouveau dossier est créé avec un nom libre. Si le nom est pris, le panneau le dit et ne crée rien.
- Le panneau commence par les disques et les raccourcis (Bureau, Téléchargements, Documents, Images) de l’utilisateur à la console.

**Les méthodes**

- La méthode ② fonctionne rarement sur les données mobiles, car l’opérateur ne donne pas d’adresse publique au téléphone.
- La méthode ③ ne fonctionne qu’en IPv4, comme AdHoc Relay. L’ordinateur distant ne doit pas se mettre en veille (voir [Par AdHoc Relay](#way-3)). Avec
  un port dynamique, le code de connexion change à chaque démarrage du programme : seul un port fixe le garde à travers un redémarrage.
- La méthode ④ avec un seul code ne fonctionne qu’en IPv4 et en TCP, sur le port de `--listen`. Si le programme demande au routeur par UPnP, le routeur
  peut donner un autre port à l’extérieur, et le code de connexion montre ce port.
- La méthode ④ avec deux codes a besoin d’une nouvelle paire de codes pour chaque observateur et après chaque coupure. Elle n’a pas de relais (TURN) : ces cas
  ont donc besoin de la méthode ③ :
  - deux NAT symétriques,
  - un téléphone sur un réseau mobile et un routeur qui ne laisse entrer que ce qu’il a demandé.

<a id="building"></a>

## Compilation

GitHub compile tout. Chaque exécution de [`build.yml`](../../.github/workflows/build.yml) produit :

- le programme pour Windows, Linux et macOS, chacun avec sa bibliothèque de chiffrement à côté,
- l’installateur de chaque programme Windows, et le paquet `.deb` pour Debian et Ubuntu,
- `THIRD_PARTY_NOTICES.md` et `SHA256SUMS.txt`, le SHA-256 de chaque fichier de la version publiée,
- l’application Android (`android/`), avec le programme comme bibliothèque, pour les ABI arm64-v8a, armeabi-v7a et x86_64,
- la page.

Quand un push vers `main` réussit toutes les compilations, le workflow publie les résultats comme la version indiquée dans
`host/Cargo.toml` (`v1.0.0`). Une nouvelle version reçoit une publication à elle. Quand la même version est compilée de nouveau, les nouveaux fichiers
remplacent les fichiers de sa publication.

Pour compiler localement :

```text
cd host
cargo build --release --locked     the program: host/target/release/adhoc-remotedesk

cd viewer
npm ci
npm run build                      the page: viewer/AdHocRemoteDesk.html, one file; viewer.html with viewer.js beside it
npm run pictures                   the pictures of this README: docs/*.svg
```

`--locked` et `npm ci` compilent avec les versions de `host/Cargo.lock` et de `viewer/package-lock.json`, et échouent quand un fichier de verrouillage ne correspond
pas à son manifeste. Pour prendre des versions plus récentes, lancez `cargo update` dans `host` ou `npm update` dans `viewer`. Lancez ensuite
`node packaging/notices.mjs` depuis la racine du dépôt, pour refaire `THIRD_PARTY_NOTICES.md` et `third-party/`.

La compilation du programme place aussi la bibliothèque de chiffrement à côté du programme. Elle prend le fichier de la version publiée à laquelle
`host/adhoc-crypto.lock` fait confiance, et vérifie son SHA-256. Quand l’empreinte n’est pas celle qui est listée, la compilation s’arrête et supprime le fichier.
Pour faire confiance à une version plus récente d’adhoc-crypto, vérifiez son commit et ses fichiers, mettez ses empreintes et son commit dans
`host/adhoc-crypto.lock` (l’en-tête de ce fichier dit comment), et testez la compilation sur chaque système. Trois variables d’environnement changent cela :

| Variable | Ce qu’elle fait |
|:--|:--|
| `ADHOC_CRYPTO=off` | La compilation ne récupère aucune bibliothèque : placez votre propre bibliothèque à côté du programme |
| `ADHOC_CRYPTO_URL` | La compilation récupère la bibliothèque à cette adresse, par exemple votre propre compilation. Elle ne vérifie pas le fichier, sauf si `ADHOC_CRYPTO_SHA256` donne l’empreinte |
| `ADHOC_CRYPTO_SHA256` | L’empreinte de 64 chiffres hexadécimaux que le fichier doit avoir, à la place de celle de `host/adhoc-crypto.lock` |

Sous Linux, installez ces bibliothèques avant de compiler le programme :

```text
sudo apt-get install pkg-config clang libclang-dev libpipewire-0.3-dev libspa-0.2-dev libpulse-dev nasm
```

<details>
<summary>L’application Android et sa signature</summary>

Pour compiler l’application Android, vous avez besoin du [NDK Android](https://developer.android.com/ndk) et de
[cargo-ndk](https://github.com/bbqsrc/cargo-ndk). La bibliothèque de chiffrement vient de sa propre version publiée et se place à côté du programme,
sous le nom que l’application charge. Le script `packaging/adhoc-crypto.sh` prend le fichier de la version à laquelle `host/adhoc-crypto.lock` fait confiance et vérifie son SHA-256 :

```text
cd host
cargo ndk -t arm64-v8a --platform 29 rustc --lib --release --crate-type cdylib
cp target/aarch64-linux-android/release/libadhoc_remotedesk.so ../android/src/main/jniLibs/arm64-v8a/
sh ../packaging/adhoc-crypto.sh fetch adhoc-crypto-android-arm64.so ../android/src/main/jniLibs/arm64-v8a/libadhoc-crypto-0.1.so

cd android
gradle assembleRelease             the app: android/build/outputs/apk/release/
```

Le workflow signe l’APK de la version publiée avec la clé des secrets du dépôt : `ANDROID_KEYSTORE`, `ANDROID_KEYSTORE_PASSWORD`
et `ANDROID_KEY_ALIAS`. Une nouvelle version s’installe ainsi par-dessus la précédente. Sans ces secrets, une clé de débogage signe
l’APK.

</details>

Après que vous avez changé la table des touches (`keymap/dom_code_data.inc`), exécutez `node keymap/gen.mjs`.

<details>
<summary>Les dossiers et les fichiers</summary>

- [`RemoteDesk.cs`](../../RemoteDesk.cs) : la description du protocole que le programme et la page utilisent.
- [`host/`](../../host) : le programme, en Rust.
  - `src/relay.rs` : la méthode ③, le code du relais, et ce que le programme fait d’une connexion après la mise en relation. La mise en relation elle-même est
    dans le runtime d’AdHoc, dans `protocol/lib/network/TCP/relay.rs`.
  - `src/portmap.rs` : la méthode ④, le port du routeur, par UPnP, NAT-PMP et PCP.
  - `src/direct.rs` : la méthode ④, WebRTC par [str0m](https://github.com/algesten/str0m).
- [`viewer/`](../../viewer) : la page, en TypeScript.
  - `src/direct.ts` : la méthode ④.
  - `src/scene.ts` : l’image de la page, dans un style dessiné à la main réalisé avec [Rough.js](https://roughjs.com), avec du texte dans la
    police [Coming Soon](https://fonts.google.com/specimen/Coming+Soon).
- [`android/`](../../android) : l’application du téléphone, en Kotlin. Elle capture l’écran et le son avec MediaProjection, contrôle le téléphone
  par son service d’accessibilité (`ControlService.kt`), et dessine les marques par-dessus les autres applications. Le programme est la bibliothèque de l’application,
  `libadhoc_remotedesk.so`, compilée depuis `host/` (`src/android/`).
- [`keymap/`](../../keymap) : la table des touches du clavier.
- [`docs/`](../../docs) : les images de ce README. `npm run pictures` les dessine à partir du code même de la page : elles montrent donc la page
  telle qu’elle est et bougent d’elles-mêmes, comme la page.

</details>

<a id="generate"></a>

<details>
<summary>Générer de nouveau le code du protocole</summary>

Après que vous avez modifié `RemoteDesk.cs`, générez de nouveau le code du protocole avec AdHocAgent :

```text
AdHocAgent RemoteDesk.cs generated
```

AdHocAgent place le code dans `host/protocol` et `viewer/protocol` selon les routes de `generated/RemoteDesk.md`. Dans une copie neuve
du dépôt, ce fichier n’a pas encore de routes. Pour les ajouter :

1. À la fin de la ligne `Machine`, ajoutez `[](/<folder of the repository>/host/protocol/)`.
2. À la fin de la ligne `Viewer`, ajoutez `[](/<folder of the repository>/viewer/protocol/)`.
3. Dans le même fichier, activez l’étape rustfmt : changez son `regexp-off` en `regexp`.
4. Exécutez AdHocAgent sur `RemoteDesk.md`.

Le dossier `generated/` reste hors du dépôt, car ses chemins appartiennent à un seul ordinateur.

</details>

<details>
<summary>Vidéo, son et Web Worker</summary>

La vidéo et le son utilisent du code écrit à la main, et non les packs générés, afin qu’une image ou un paquet n’alloue aucune mémoire :

- `Machine.VideoPacket` des deux côtés : `Frame` dans `host/src/video.rs` et dans `viewer/src/worker/video.ts`.
- `AudioPacket` sur la page : `Sound` dans `viewer/src/worker/sound.ts`.

Le codec et la vitesse de la vidéo suivent les observateurs :

- `Viewer.Hello.codecs` liste les codecs que la page décode. Pour chaque écran, `host/src/video.rs` prend le meilleur codec que
  les encodeurs de la plateforme (`codecs()` dans `host/src/<platform>/video.rs`) et tous ses observateurs ont. `Machine.VideoFormat.codec`
  dit à la page lequel elle reçoit.
- `Congestion` dans `host/src/video.rs` fixe le débit à partir des temps d’aller-retour que les observateurs signalent. `Viewer.VideoControl.max_kbps`
  est la limite que le bouton **Débit** fixe.

`RemoteDesk.cs` liste ces packs après `--` dans les commentaires des hôtes. Le programme nomme son type dans le bloc `_allocator`
de `host/protocol/gen/machine.rs`, et un bloc modifié reste quand AdHocAgent génère de nouveau le code.

La connexion de la page s’exécute dans un Web Worker (`viewer/src/worker/`). La page elle-même garde l’écran, les boutons et la saisie
(`viewer/src/*.ts`). `npm run build` met les deux dans `viewer.js`, puis met `viewer.js` dans `AdHocRemoteDesk.html`.

</details>

<a id="license"></a>

## Licence

AdHoc RemoteDesk est sous licence [PolyForm Shield License 1.0.0](../../LICENSE).

Vous pouvez l’utiliser, le modifier et le donner à d’autres pour tout usage, sauf pour fournir un produit qui lui fait concurrence. La concurrence se juge d’après la fonction : un produit qui fait le même travail est concurrent, même s’il est gratuit.

La bibliothèque d’exécution du protocole, dans `host/protocol/lib` et `viewer/protocol/lib`, a la même licence. Le code généré par AdHoc (les dossiers `gen`) n’a aucune restriction. Les parties de tiers gardent leurs propres licences.

Les logiciels tiers du programme, de la page et de l’application, et leurs licences : [THIRD_PARTY_NOTICES.md](../../THIRD_PARTY_NOTICES.md).
