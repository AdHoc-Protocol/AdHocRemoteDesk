# AdHoc RemoteDesk

<p align="center">
<a href="../../README.md">English</a> ·
<a href="README.zh-CN.md">简体中文</a> ·
<a href="README.zh-TW.md">繁體中文</a> ·
<a href="README.ja.md">日本語</a> ·
<a href="README.ko.md">한국어</a> ·
<a href="README.de.md">Deutsch</a> ·
<a href="README.fr.md">Français</a> ·
<b>Español</b> ·
<a href="README.pt.md">Português</a> ·
<a href="README.it.md">Italiano</a>
</p>

Vea y controle un equipo o un teléfono desde un navegador. El equipo remoto puede ejecutar Windows, Linux, macOS o Android. No
instala nada de su lado: la página funciona en Chrome o Edge, en un equipo, una tableta o un teléfono. La conexión está cifrada de
extremo a extremo.

AdHoc RemoteDesk es su propio TeamViewer o AnyDesk. Ofrece la misma ayuda a distancia, pero ninguna empresa se interpone. El
equipo remoto ejecuta un programa (un teléfono ejecuta una aplicación) y usted abre una página. La página y el programa se
encuentran por sí solos: en una misma red, por internet, mediante un retransmisor propio o de forma directa.

| | TeamViewer, AnyDesk y similares | AdHoc RemoteDesk |
|:--|:--|:--|
| Quién le conecta | los servidores de la empresa, mediante el ID del dispositivo | nadie: la página y el programa se encuentran directamente, o a través de un retransmisor que usted mismo ejecuta |
| Qué necesita para conectar | un ID y una contraseña de su servicio | la cadena que imprime el programa, con el token incluido |
| En su dispositivo | su aplicación | una página en Chrome o Edge, en un equipo o un teléfono: un solo archivo, `AdHocRemoteDesk.html` |

En la imagen, su dispositivo y el equipo remoto están cada uno detrás de un router. La pantalla, el sonido, el portapapeles y los
archivos llegan a usted, y su teclado, mouse, pantalla táctil y micrófono van al equipo remoto.

![Usted ve y controla el equipo remoto desde un navegador, por internet](../overview.svg)

> [!IMPORTANT]
> **AdHoc RemoteDesk está hecho con [AdHoc](https://github.com/AdHoc-Protocol/AdHoc-protocol), un generador de código de red.
> Sin AdHoc, este proyecto no existiría.**
>
> Un archivo de C# de unas 780 líneas, [`RemoteDesk.cs`](../../RemoteDesk.cs), en la raíz del repositorio, describe toda la capa de
> red. A partir de este archivo, AdHoc genera unas 79 000 líneas de código de red en Rust y TypeScript.
>
> **Cualquiera puede ampliar el protocolo y añadir cualquier función en unos cinco minutos.** Vea [Hecho con AdHoc](#built-with-adhoc).

## Qué hace

- **Ver y controlar.** Usted ve la pantalla y usa el teclado, el mouse y el tacto con hasta diez dedos. Una pantalla grande se ve
  píxel por píxel, o se amplía con dos dedos.
- **Sonido en ambos sentidos.** Su dispositivo reproduce el sonido del equipo remoto, y los altavoces del equipo remoto reproducen
  su micrófono. El sonido se comprime (Opus), por lo que se oye bien también por internet.
- **Portapapeles en ambos sentidos.** Copie texto, una imagen o archivos en un lado y péguelos en el otro.
- **Archivos en ambos sentidos.** Envíe archivos al equipo remoto, o deje que el usuario remoto elija un archivo para usted.
- **Sin nadie allí.** El programa puede iniciarse con Windows como servicio. Así usted se conecta tras un reinicio, en la pantalla
  de inicio de sesión y en los avisos de Windows (UAC), sin nadie frente al equipo remoto.
- **Reiniciar y activar.** Reinicie el equipo remoto desde la página y vuelva a conectar cuando esté de nuevo disponible. Active
  un equipo suspendido mediante otro equipo de su red (Wake-on-LAN).
- **Privacidad.** La pantalla del equipo remoto se pone en negro para quien esté allí, y su propio mouse y teclado no hacen nada,
  mientras usted trabaja (Windows).
- **El usuario remoto decide.** El usuario remoto elige lo que pueden hacer los visores: controlar, portapapeles, archivos,
  sonido, micrófono, privacidad, reinicio.
- **Dibujar sobre la pantalla.** Muestre al usuario remoto dónde tocar, en lugar de explicarlo. Sus líneas, círculos y flechas se
  desvanecen solos.
- **Varios a la vez.** Hasta 8 visores pueden conectarse a un equipo, y uno de ellos lo controla. Una página reúne varios
  equipos: en pestañas, en mosaico, flotando, o cada uno en su propia ventana.
- **Teléfonos, en ambos sentidos.** Un teléfono Android es un equipo remoto como cualquier otro. Usted lo ve y lo controla, con sus
  botones Atrás, Inicio y Aplicaciones recientes. Un teléfono también puede ser su dispositivo: la página en su navegador
  controla un equipo. Una fila de teclas aporta las que un teléfono no tiene (Ctrl, Alt, Win, Esc, F1-F12).
- **Ninguna empresa en medio.** La página y el programa se encuentran directamente, o a través de un retransmisor que usted
  mismo ejecuta. Todos los datos entre ellos están cifrados ([Noise](https://noiseprotocol.org/)), y solo entra quien tiene el
  token.
- **La cadena con la cámara.** El programa también muestra su cadena como código QR. La página en un teléfono lee el código con
  la cámara y guarda el equipo con el nombre que usted le dé. La próxima vez, una pulsación vuelve a conectar.
- **Un retransmisor también para otros servidores.** En el método ③, el retransmisor puede llevar a Escritorio remoto de Windows,
  a SSH o a cualquier otro puerto, en lugar de a AdHoc RemoteDesk. Entonces usted se conecta con el programa propio de cada
  servidor.

<a id="built-with-adhoc"></a>
## Hecho con AdHoc

AdHoc RemoteDesk es posible gracias a [AdHoc](https://github.com/AdHoc-Protocol/AdHoc-protocol). AdHoc es un generador de código
para protocolos binarios. Usted describe la capa de red de todo un sistema en un archivo de C#. Después AdHoc genera el código de
red en los lenguajes que usted elija.

AdHoc RemoteDesk tiene un archivo así, [`RemoteDesk.cs`](../../RemoteDesk.cs). Describe el programa, la página, cada mensaje entre
ellos y el orden de la sesión. A partir de este archivo, AdHoc genera:

- el código de red del programa en Rust (la aplicación Android usa el mismo código),
- el código de red de la página en TypeScript,
- los mensajes binarios, pequeños en la red e idénticos byte a byte en ambos lados,
- el cifrado: el protocolo de enlace Noise XX, la comprobación de la clave y el token,
- el transporte: WebSocket, TCP y el encuentro en AdHoc Relay.

**Lea la descripción del protocolo: [`RemoteDesk.cs`](../../RemoteDesk.cs).** Está en la raíz del repositorio. Sus comentarios
explican cada parte, así que puede leerlo aunque no conozca AdHoc.

**Después compárela con el código generado.** Abra la descripción y el código generado uno junto al otro. Cada paquete de la
descripción se convierte en una estructura en Rust y en una clase en TypeScript, con los mismos campos y los mismos comentarios:

| En `RemoteDesk.cs` | En Rust, para el programa | En TypeScript, para la página |
|:--|:--|:--|
| El paquete `Viewer.Hello`, el inicio de sesión | [`viewer_hello.rs`](../../host/protocol/gen/__/viewer_hello.rs) | [`Viewer_Hello.ts`](../../viewer/protocol/gen/__/Viewer_Hello.ts) |
| Todos los paquetes | [`host/protocol/gen/__/`](../../host/protocol/gen/__/) | [`viewer/protocol/gen/__/`](../../viewer/protocol/gen/__/) |
| La conexión `Session` y sus estados | [`host/protocol/gen/session/`](../../host/protocol/gen/session/) | [`viewer/protocol/gen/Session/`](../../viewer/protocol/gen/Session/) |
| El entorno de ejecución de AdHoc: sockets, WebSocket, Noise, el retransmisor | [`host/protocol/lib/`](../../host/protocol/lib/), [`host/src/lib_extra/`](../../host/src/lib_extra/) | [`viewer/protocol/lib/`](../../viewer/protocol/lib/) |

| Parte | Líneas | Quién la escribe |
|:--|--:|:--|
| `RemoteDesk.cs`, la descripción de la capa de red, con sus comentarios | unas 780 | una persona |
| El código de red en Rust y TypeScript | unas 79 000 | AdHoc |
| La pantalla, el sonido, la entrada y la página | unas 25 000 | una persona |

Sin AdHoc, una persona escribe el código de red dos veces, en Rust y en TypeScript. Después la persona debe mantener ambos
sincronizados en cada cambio, porque un solo byte erróneo rompe la conexión. Con AdHoc, un cambio son unas pocas líneas en la
descripción, y AdHoc vuelve a generar el código de ambos lados.

### Añada una función en cinco minutos

Cualquiera puede ampliar el protocolo y añadir la función que necesite, en unos cinco minutos. No escribe código de red a mano.
Por ejemplo, estos son todos los pasos para que la página envíe una nota breve al programa:

1. **En [`RemoteDesk.cs`](../../RemoteDesk.cs)**, añada una clase para el mensaje en el lado que lo envía. La página envía la
   nota, así que la clase va en `Viewer`:

   ```csharp
   public class Note { [D(+256)] string text; }
   ```

2. **En el mismo archivo**, añada el nombre `Viewer.Note` a la lista del estado de sesión `Working`. Así la página puede enviar el
   mensaje mientras la sesión está abierta.
3. **Genere el código de nuevo** con AdHocAgent: vea [Generar de nuevo el código del protocolo](#generate). AdHoc escribe el código
   nuevo para ambos lados.
4. **Envíe el mensaje en un lado y recíbalo en el otro.** La página llama a `send_Viewer_Note`. El programa añade su
   controlador a `on_receive_d::Viewer_Note`.

El mensaje va en binario y cifrado, y ambos lados comprueban su tamaño (como máximo 256 caracteres en `text`).

**¿Está creando un programa en red propio?** Describa su capa de red en un archivo y deje que
[AdHoc](https://github.com/AdHoc-Protocol/AdHoc-protocol) escriba el código.

## Contenido

| Sección | Qué contiene |
|:--|:--|
| [Inicio rápido](#quick-start) | Descargar e instalar.<br>Controlar un equipo, un teléfono, o desde un teléfono |
| [El primer inicio](#the-first-start) | Qué permite el usuario remoto en el primer inicio, en cada sistema |
| [Ajustes del programa](#settings-of-the-program) | Qué pueden hacer los visores.<br>Iniciar con Windows: conectar sin nadie allí |
| [Cómo conectar](#how-to-connect) | Cuál es su método.<br>Cada método paso a paso, con imágenes |
| [Al conectar](#when-you-connect) | Cifrado, la clave, el token |
| [Sus equipos](#your-computers) | El teléfono lee el código QR de la cadena.<br>La página guarda los equipos por nombre: una pulsación conecta |
| [En una sesión](#in-a-session) | La barra, dibujar, varios visores, varios equipos |
| [Android](#android) | Un teléfono como equipo remoto, qué permitir en él, un teléfono como su dispositivo |
| [Opciones del programa](#program-options) | Opciones para una consola, un script o un servicio |
| [Seguridad](#safety) | Quién puede entrar y qué se guarda y dónde |
| [Cuando algo falla](#when-something-goes-wrong) | Qué dicen la página y el programa, y qué hacer |
| [Límites](#limits) | Qué no funciona y dónde |
| [Compilación](#building) | Para desarrolladores |
| [Licencia](#license) | La licencia del producto |

<a id="quick-start"></a>
## Inicio rápido

<a id="download"></a>
### Descargar

Descargue los archivos que necesite de la [última versión](https://github.com/AdHoc-Protocol/AdHocRemoteDesk/releases/latest):

| Para | Archivo |
|:--|:--|
| El equipo remoto con Windows | [`adhoc-remotedesk-windows-x64.zip`](https://github.com/AdHoc-Protocol/AdHocRemoteDesk/releases/latest/download/adhoc-remotedesk-windows-x64.zip) |
| El equipo remoto con Windows de 32 bits | [`adhoc-remotedesk-windows-x86.zip`](https://github.com/AdHoc-Protocol/AdHocRemoteDesk/releases/latest/download/adhoc-remotedesk-windows-x86.zip) |
| El equipo remoto con Windows en ARM | [`adhoc-remotedesk-windows-arm64.zip`](https://github.com/AdHoc-Protocol/AdHocRemoteDesk/releases/latest/download/adhoc-remotedesk-windows-arm64.zip) |
| El equipo remoto con Linux | [`adhoc-remotedesk-linux-x64.tar.gz`](https://github.com/AdHoc-Protocol/AdHocRemoteDesk/releases/latest/download/adhoc-remotedesk-linux-x64.tar.gz) |
| El equipo remoto con macOS, Apple silicon | [`adhoc-remotedesk-macos-arm64.tar.gz`](https://github.com/AdHoc-Protocol/AdHocRemoteDesk/releases/latest/download/adhoc-remotedesk-macos-arm64.tar.gz) |
| El equipo remoto con macOS, Intel | [`adhoc-remotedesk-macos-x64.tar.gz`](https://github.com/AdHoc-Protocol/AdHocRemoteDesk/releases/latest/download/adhoc-remotedesk-macos-x64.tar.gz) |
| El teléfono o la tableta remotos con Android 10 o posterior | [`AdHocRemoteDesk.apk`](https://github.com/AdHoc-Protocol/AdHocRemoteDesk/releases/latest/download/AdHocRemoteDesk.apk) |
| Su dispositivo: un equipo, una tableta, un teléfono | [`AdHocRemoteDesk.html`](https://github.com/AdHoc-Protocol/AdHocRemoteDesk/releases/latest/download/AdHocRemoteDesk.html): la página, en un solo archivo |

Descomprima el programa en una carpeta propia. La biblioteca de cifrado que está junto al programa es parte del programa, así que
no la mueva de allí. La versión publicada también tiene `SHA256SUMS.txt`, con el SHA-256 de cada archivo, para comprobar una
descarga. También puede compilar todos los archivos usted mismo, vea [Compilación](#building).

¿Necesita solo Escritorio remoto de Windows, SSH u otro puerto a través de un retransmisor, sin AdHoc RemoteDesk? Entonces los
pequeños scripts de [AdHoc Relay](https://github.com/AdHoc-Protocol/AdHocRelay#any-port-of-the-server) lo hacen por sí solos, y no
instala nada más. El programa `adhoc-remotedesk` también puede hacer lo mismo: vea [El retransmisor para otros servidores](#relay).

<a id="macos-not-opened"></a>
En macOS, `adhoc-remotedesk` descargado con un navegador no se inicia con doble clic: macOS muestra **"adhoc-remotedesk" Not Opened: Apple could not verify "adhoc-remotedesk" is free of malware**.

<details>
<summary>macOS: cómo iniciar el programa</summary>

El navegador marca cada archivo que descarga. macOS abre un programa marcado solo cuando está firmado con un Apple Developer ID.
Pero `adhoc-remotedesk` no está firmado.

La forma más sencilla es descargar el programa con Terminal, no con un navegador. `curl` no marca lo que descarga, así que macOS
no detiene el programa. Una línea descarga el programa, lo descomprime y lo inicia:

- Apple silicon (M1, M2 y posteriores):

  ```bash
  mkdir -p ~/adhoc-remotedesk && cd ~/adhoc-remotedesk && curl -L https://github.com/AdHoc-Protocol/AdHocRemoteDesk/releases/latest/download/adhoc-remotedesk-macos-arm64.tar.gz | tar -xz && ./adhoc-remotedesk
  ```

- Intel:

  ```bash
  mkdir -p ~/adhoc-remotedesk && cd ~/adhoc-remotedesk && curl -L https://github.com/AdHoc-Protocol/AdHocRemoteDesk/releases/latest/download/adhoc-remotedesk-macos-x64.tar.gz | tar -xz && ./adhoc-remotedesk
  ```

Para iniciar el programa la próxima vez, escriba `~/adhoc-remotedesk/adhoc-remotedesk` en Terminal. O haga doble clic en
`adhoc-remotedesk` en la carpeta `adhoc-remotedesk` de su carpeta personal. La misma línea de nuevo actualiza el programa a la
última versión.

Si ya descargó el programa con un navegador, pulse **Done** en el mensaje. Después use una de estas formas:

- Quite la marca de la carpeta del programa. Esto quita la marca del programa y de su biblioteca a la vez. En Terminal, escriba
  `xattr -dr com.apple.quarantine ` con un espacio al final, arrastre la carpeta del programa a la ventana y pulse **Return**:

  ```bash
  xattr -dr com.apple.quarantine ~/Downloads/adhoc-remotedesk-macos-arm64
  ```

- O, sin Terminal, abra System Settings > Privacy & Security. Abajo, en **"adhoc-remotedesk" was blocked**, pulse
  **Open Anyway** y escriba su contraseña. Después macOS puede detener la biblioteca de cifrado de la misma manera: haga lo mismo
  una vez más para la biblioteca.

❌ En las versiones recientes de macOS, el clic derecho y **Open** ya no dejan pasar un programa.

</details>

### Instalar

Los archivos de [Descargar](#download) se ejecutan tal cual, así que no hace falta un instalador. Cada sistema tiene además un
instalador o un script que coloca el programa en su sitio y lo inicia con su sesión. Sus fuentes están en la carpeta
[`packaging`](../../packaging).

**Windows.** Descargue `adhoc-remotedesk-windows-x64-setup.exe` y ejecútelo como administrador. Para Windows de 32 bits, use
`adhoc-remotedesk-windows-x86-setup.exe`. Para Windows en ARM, use `adhoc-remotedesk-windows-arm64-setup.exe`. El instalador no
está firmado, así que SmartScreen puede mostrar **Windows protected your PC**: pulse **More info** y luego **Run anyway**. El
instalador:

- copia el programa y su biblioteca en `C:\Program Files\AdHoc RemoteDesk` y añade una entrada en el menú Inicio. La entrada pide
  derechos de administrador en cada inicio, porque el programa guarda su clave junto a sí mismo;
- añade una regla del Firewall de Windows para el puerto TCP y UDP `8765` en las redes privadas y de dominio. Windows pregunta por el
  firewall solo cuando un usuario inicia el programa. Un servicio no recibe la pregunta, así que necesita la regla;
- si se le pide, crea el servicio ([Iniciar con Windows](#start-with-windows)).

El desinstalador quita el programa, el servicio y la regla. Conserva la clave y los ajustes. Pulse **Yes** cuando pregunte si
también debe eliminarlos. Para cambiar el puerto de la regla, ejecute `firewall.ps1` desde la carpeta del programa como
administrador, por ejemplo `powershell -ExecutionPolicy Bypass -File firewall.ps1 -Action Add -Port 9000`.

Para una instalación o desinstalación silenciosa, use estas opciones. `/TASKS` indica las tareas que se ejecutan: `firewall`,
`service`, `elevate`, `desktopicon`.

```text
adhoc-remotedesk-windows-x64-setup.exe /VERYSILENT /SUPPRESSMSGBOXES /NORESTART /TASKS="firewall,service"
"C:\Program Files\AdHoc RemoteDesk\unins000.exe" /VERYSILENT /SUPPRESSMSGBOXES /NORESTART /PURGE
```

`/PURGE` elimina también la clave y los ajustes. No use `/DIR`: el servicio siempre se ejecuta desde
`C:\Program Files\AdHoc RemoteDesk`.

**Linux.** En Debian y Ubuntu, descargue `adhoc-remotedesk-linux-x64.deb` e instálelo. Después inicie el programa, o active su
servicio:

```bash
sudo apt install ./adhoc-remotedesk-linux-x64.deb
adhoc-remotedesk
systemctl --user enable --now adhoc-remotedesk
```

El servicio es un servicio del usuario, no del sistema. Se inicia con su sesión gráfica, porque el programa captura la pantalla y
la entrada de esa sesión. Un servicio del sistema no tiene sesión y no puede hacerlo. En un equipo donde no hay nadie, active el
inicio de sesión automático del escritorio. La cadena que debe entregar está en `journalctl --user -u adhoc-remotedesk`. Ponga las
[opciones](#program-options) en `~/.config/adhoc-remotedesk/options`, en una sola línea, como
`ADHOC_OPTIONS=--relay Tr7kQ2xZp4Lm9sWd>router.example.org:40000>`. El programa guarda su clave y sus ajustes en
`~/.local/share/adhoc-remotedesk`. Para otras distribuciones, descomprima `adhoc-remotedesk-linux-x64.tar.gz` y ejecute
`./install.sh` en su carpeta. Instala para usted, o para todos los usuarios con `sudo`. Activa el servicio solo con `--enable`.

**macOS.** Descomprima `adhoc-remotedesk-macos-arm64.tar.gz` (o `-x64`, para Intel) y ejecute `./install.sh` en su carpeta.
Coloca el programa en `~/Library/Application Support/AdHoc RemoteDesk` y añade un agente que se inicia al iniciar sesión. Inicia
el agente solo con `--enable`. El primer inicio necesita los permisos de [El primer inicio](#the-first-start): **Screen Recording**
y **Accessibility**.

### Controlar un equipo

Estos pasos le conectan cuando el equipo remoto y su dispositivo están en una misma casa u oficina.

1. **En el equipo remoto**, haga doble clic en `adhoc-remotedesk` (`adhoc-remotedesk.exe` en Windows). El programa abre su
   ventana y pregunta cómo se conectará usted.
2. **En el equipo remoto**, pulse el número del método: **1** para una misma casa u oficina. La tecla sola es la respuesta, así
   que no pulse **Enter** después.

   ```text
    🧭 How will the viewer reach this computer?

       1  🏠  From this network   the same home or office
       2  🌍  From the internet   this computer or its router has a public address
       3  🤝  Relay               AdHoc Relay on a router of yours
       4  ⚡  Direct              nothing to set up

    Press 1, 2, 3 or 4 › 1  🏠 From this network
   ```

   El programa muestra la cadena en un marco y la pone en el portapapeles. La cadena contiene todo lo que necesita la página: la
   dirección, el puerto y, después de `/`, el token.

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

3. **En el equipo remoto**, pegue la cadena en un mensaje y envíela a quien se conecta.
4. **En su dispositivo**, abra `AdHocRemoteDesk.html` en Chrome o Edge.
5. **En su dispositivo**, pulse el número que pulsó el equipo remoto, aquí **1**.
6. **En su dispositivo**, pegue la cadena, tal como llegó, en el campo de la flecha que viene del equipo remoto. Este campo tiene
   la etiqueta **Su cadena llega a usted: péguela aquí**.

   La página se conecta al instante y usted no pulsa nada más. Una cadena que escribe a mano se conecta cuando pulsa **Enter**.

Después de pegar la cadena, la página se ve así:

![Método 1 en la página: la cadena está pegada y la página llega al equipo remoto en la misma red](../page-1-ready.svg)

La imagen muestra lo que ocurre en el método que eligió. Dibuja su equipo, el equipo remoto, sus routers y lo que hay entre
ellos: una casa para una misma red, o una nube para internet. Los colores muestran el estado de cada parte:

- **Naranja**: la página espera esta parte.
- **Azul**: esta parte está en camino, y una luz recorre su trayecto.
- **Verde**: esta parte está lista, y unos pulsos recorren su trayecto en ambos sentidos.
- **Pálido**: esta parte falló, y su pulso se detiene. Las palabras junto a ella dicen qué comprobar.

Los métodos ②, ③ y ④ de [Cómo conectar](#how-to-connect) muestran sus propias imágenes. En la página, bajo la imagen, **Qué ocurre, en detalle**
abre el registro de cada paso: las direcciones, los tiempos y las respuestas de los servidores STUN.

❌ La dirección sola no basta, porque sin el token el equipo remoto no deja entrar a nadie. Envíe la cadena completa, o la
dirección y el token.

La ventana del programa recuerda su respuesta, así que la próxima vez basta con **Enter**. En el método ③ usted pega la cadena del
retransmisor una sola vez: la única cadena que copia la página de AdHoc Relay, como `Tr7kQ2xZp4Lm9sWd👉router.example.org:40000👉`.
Después, el programa la ofrece de nuevo. El programa guarda lo que recuerda en `adhoc-remotedesk.settings`, junto al programa. La
ventana permanece abierta mientras el programa se ejecuta, y cerrar la ventana detiene el programa.

Eso es todo cuando ambos están en una misma casa u oficina. Desde otra red, vea [Cómo conectar](#how-to-connect), que explica
cuatro métodos.

### Controlar un teléfono

1. **En el teléfono**, instale `AdHocRemoteDesk.apk` y ábralo. Android pide una vez que se permitan aplicaciones de este origen.
2. **En el teléfono**, elija el método, como en un equipo, y pulse **Show this screen**.
3. **En el teléfono**, en la ventana de Android, elija **the entire screen** y pulse **Start**.
4. **En el teléfono**, envíe la cadena a quien se conecta. La cadena está de inmediato en el portapapeles del teléfono, y
   **Share**, bajo la cadena, la entrega a una aplicación de mensajería.
5. **En su dispositivo**, abra la página, pulse el número del método y pegue la cadena. Usted ve la pantalla del teléfono.
6. **En el teléfono, una sola vez**, el usuario remoto permite dos cosas en los ajustes del teléfono. Después puede controlar el
   teléfono y dibujar sobre él. Vea [Qué permitir en el teléfono](#what-to-allow-on-the-phone).

### Controlar desde un teléfono

Abra `AdHocRemoteDesk.html` en Chrome en su teléfono o tableta, y pegue la cadena del equipo remoto, como en un equipo.

Si está junto al equipo remoto, el teléfono puede leer la cadena con su cámara:

1. **En su teléfono**, pulse **📷 Escanear** junto al campo de la cadena.
2. **En su teléfono**, apunte la cámara al código QR que el programa muestra bajo su cadena.
3. **En su teléfono**, la página pregunta **¿Qué equipo es?**: escriba un nombre. La página guarda el equipo con este nombre, vea
   [Sus equipos](#your-computers).

En un teléfono, la barra se ajusta a la pantalla estrecha, sus dedos funcionan como tacto y dos dedos amplían. Vea
[Un teléfono como su dispositivo](#a-phone-as-your-device).

<a id="the-first-start"></a>
## El primer inicio

En algunos sistemas, el usuario remoto debe permitir compartir la pantalla en el primer inicio. Android vuelve a preguntar en cada
inicio:

| Sistema del equipo remoto | Qué hace el usuario remoto |
|:--|:--|
| Windows | Nada.<br>Cuando Windows pregunta si `adhoc-remotedesk` puede recibir conexiones, lo permite |
| Linux con X11 | Nada |
| Linux con Wayland | Permite compartir la pantalla y la entrada en el cuadro de diálogo del escritorio.<br>El programa recuerda la respuesta |
| macOS | Activa **Screen Recording** y **Accessibility** para el programa en System Settings > Privacy & Security.<br>Después inicia el programa de nuevo |
| Android | Permite mostrar la pantalla en cada inicio, porque Android pregunta cada vez.<br>Una vez: activa el control en los ajustes de accesibilidad, y permite que la aplicación se muestre sobre otras aplicaciones para las marcas que usted dibuja |

<a id="settings-of-the-program"></a>
## Ajustes del programa

En la ventana del programa, en la primera pregunta, pulse **5** para los ajustes. Pulse un número para activar o desactivar un
elemento, o **9** para un token nuevo. Pulse **Enter** para volver. El programa guarda los ajustes y el token en
`adhoc-remotedesk.settings`, junto al programa.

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

**Qué puede hacer el visor (1-7).** Lo que el usuario remoto desactiva (⛔), el programa lo rechaza y la página no lo ofrece. Con
**1** desactivado, usted solo mira. Desde una consola o un script, `--deny` hace lo mismo (vea [Opciones del programa](#program-options)).
Si el servicio ejecuta el programa, este toma un cambio cuando usted lo desactiva y lo activa de nuevo con **8**.

**Browse (0).** Este elemento está desactivado al principio. Cuando está activado, un visor que controla el equipo puede usar el
panel de archivos de la página: abre los discos y las carpetas del equipo, crea una carpeta, toma archivos y carpetas de él, y elige
la carpeta para los archivos que envía. Browse solo funciona cuando el elemento **3** está activado. El programa lee y escribe con
los derechos del usuario de la consola. Desde una consola o un script, `--allow browse` hace lo mismo.

**Change (m).** Este elemento está desactivado al principio. Cuando está activado, un visor que controla el equipo también puede
cambiar el nombre, mover, copiar y eliminar los archivos y carpetas que ve en el panel de archivos. Change solo funciona cuando
**Browse** está activado, y el menú lo indica cuando no lo está. Eliminar mueve el elemento a la papelera del usuario de la consola
y nunca lo elimina definitivamente. Desde una consola o un script, `--allow browse,modify` hace lo mismo.

<a id="file-activity"></a>
**File activity (f).** El programa imprime una línea por cada evento de archivo, en inglés en todos los idiomas: la hora (horas,
minutos, segundos), el visor, la ruta completa, el tamaño y el resultado. Los eventos son: una carpeta listada, un archivo
recibido, un archivo enviado, una carpeta
creada, un elemento renombrado, movido, copiado o eliminado, un pegado de archivos, y cada rechazo. Cuando un visor se va, o deja
de controlar el equipo, el programa imprime la suma de su actividad de archivos: cuántas carpetas, archivos y bytes, y cuántos
rechazos. El programa conserva las últimas 5000 líneas. Pulse **f** en este menú, o **F** mientras el programa se ejecuta, para
imprimirlas de nuevo. Un nombre que eligió un visor se muestra depurado: un carácter de control, un carácter que invierte el
texto y un salto de línea se muestran como un carácter de reemplazo, de modo que un nombre no pueda crear una línea falsa. El
programa escribe estas líneas solo en su ventana. El servicio de Windows no tiene ventana, así que allí las líneas se pierden, y el
programa no guarda ningún archivo con ellas. Con el servicio, el registro del servicio contiene las demás noticias.

<a id="start-with-windows"></a>
**Start with Windows (8), solo en Windows.** El programa se convierte en un servicio de Windows. Entonces:

- Se inicia con Windows, antes de que nadie inicie sesión, y vuelve a iniciarse solo si se detiene.
- Usted ve y controla la pantalla de inicio de sesión y los avisos de Windows (UAC). **Ctrl+Alt+Del** en el menú ⋯ también
  funciona.
- Usa el token que guarda el programa, así que la cadena sigue siendo la misma de un inicio al siguiente.
- Puede reiniciar el equipo remoto desde la página y volver a conectar cuando esté de nuevo disponible, sin nadie allí.

Para activarlo:

1. **El usuario remoto** elige primero el método (**1**, **2**, **3** o **4**) e inicia el programa una vez. El servicio lo inicia
   de esa manera.
2. **El usuario remoto** pulsa **5**, luego **8**, y confirma en el aviso de Windows.
3. **El programa** se copia en `C:\Program Files\AdHoc RemoteDesk` y crea allí el servicio. Muestra la cadena y la pone en el
   portapapeles.
4. **El usuario remoto** le envía la cadena una sola vez. Sigue siendo la misma tras un reinicio.

Para desactivarlo, pulse **5** y luego **8** otra vez. El servicio escribe lo que hace en `adhoc-remotedesk-service.log`, en
`C:\Program Files\AdHoc RemoteDesk`.

✅ La cadena sigue siendo la misma tras un reinicio en el método ③ con un [puerto fijo](#way-3), en el método ①, y en el método ②
cuando la dirección no cambia.

❌ El método ④ con dos cadenas necesita que alguien en el equipo remoto pegue la cadena de la página, así que no funciona sin
nadie allí.

<a id="new-token"></a>
**New token (9).** El programa crea su token en el primer inicio y lo conserva, así que el token de la cadena no cambia. Pulse
**9** cuando las cadenas entregadas antes ya no deban dejar entrar a nadie. El programa crea un token nuevo y muestra la cadena
nueva en su próximo inicio. Si el servicio ejecuta el programa, desactive el servicio y actívelo de nuevo con **8**.

<a id="how-to-connect"></a>
## Cómo conectar

Hay cuatro métodos para conectar. El método que le sirve depende de dónde están el equipo remoto y su dispositivo. Encuentre su
caso en esta tabla:

| Método | Cuándo usarlo | Qué configurar | La cadena que pega en la página |
|:--|:--|:--|:--|
| [1️⃣ Misma red](#way-1) | Ambos dispositivos están en una misma casa, una misma oficina o en un mismo Wi-Fi | Nada | `192.168.1.20:8765/K7QM2XHP9RTA4WZD8CNE-24NDRCK9` |
| [2️⃣ Desde internet](#way-2) | El equipo remoto tiene una dirección pública, o su router redirige un puerto hacia él | Un puerto redirigido | `203.0.113.7:8765/K7QM2XHP9RTA4WZD8CNE-24NDRCK9` |
| [3️⃣ Por AdHoc Relay](#way-3) | Ambos dispositivos están detrás de un NAT y nadie puede redirigir un puerto | Un retransmisor, una sola vez | `router.example.org:41933/K7QM2XHP9RTA4WZD8CNE-24NDRCK9` |
| [4️⃣ Directa](#way-4) | Ambos dispositivos están detrás de un NAT y usted no tiene retransmisor | Nada | `203.0.113.7:8765/K7QM2XHP9RTA4WZD8CNE-24NDRCK9` cuando el router del equipo remoto abre un puerto.<br>Si no, `rd1a.…`, la respuesta del programa a la cadena de su página |

En los métodos ①-③, y en el método ④ con una cadena, su dispositivo llama al equipo remoto. En el método ④ con dos cadenas, la
página y el programa se buscan mutuamente.

Todos los métodos necesitan el token. En los métodos ①-③, y en el método ④ con una cadena, el token está en la cadena, después de
`/`. Pegue la cadena completa en la página, exactamente como la imprimió el programa. En el método ④ con dos cadenas, la
respuesta del programa lleva el token.

La aplicación del teléfono ofrece los mismos cuatro métodos, como mosaicos. Los pasos son los mismos, pero en el teléfono el
usuario remoto toca **Show this screen** en lugar de iniciar el programa. La aplicación pone la cadena en el portapapeles del
teléfono, y **Share** también la envía.

✅ Puede que quiera conectar más tarde, horas o días después de recibir la cadena. Entonces el equipo remoto debe seguir
encendido, con el programa en ejecución. Mientras el programa se ejecuta, impide por sí mismo que el equipo se suspenda. La
pantalla puede oscurecerse, y eso no detiene el programa. Una suspensión pedida a mano, o una tapa cerrada, sí suspende el equipo,
y un equipo suspendido no deja entrar a nadie: [Wake-on-LAN](#your-computers) puede activarlo.

<a id="way-1"></a>

### 1️⃣ Misma red

Use este método cuando su dispositivo y el equipo remoto están en la misma red: una misma casa, una misma oficina o un mismo
Wi-Fi.

1. **El usuario remoto** inicia `adhoc-remotedesk` y pulsa **1**. El programa imprime la cadena para esta red y la pone en el
   portapapeles, por ejemplo `192.168.1.20:8765/K7QM2XHP9RTA4WZD8CNE-24NDRCK9`.
2. **El usuario remoto** le envía la cadena. El token está en ella.
3. **Usted** pulsa **1** en la página y pega la cadena en el campo de su flecha. La página se conecta.

Si el equipo remoto está en varias redes (un cable y Wi-Fi, o una VPN), el programa imprime su dirección en una de ellas. Para
encontrar su dirección en otra red:

- **Windows**: ejecute `ipconfig` en un terminal y busque la línea `IPv4 Address`, como `192.168.1.20`.
- **Linux**: ejecute `ip -4 addr` y busque la línea `inet` del Wi-Fi o del cable.
- **macOS**: abra System Settings > Network > la conexión en uso > Details.

Si su dispositivo está en esa otra red, el usuario remoto pone esa dirección en la cadena, en lugar de la impresa.

✅ Cuando Windows pregunta si `adhoc-remotedesk` puede recibir conexiones, el usuario remoto lo permite para las redes privadas.

❌ Un Wi-Fi para invitados suele mantener separados sus dispositivos: use el Wi-Fi principal.

<a id="way-2"></a>

### 2️⃣ Desde internet

Use este método cuando se puede llegar al equipo remoto en una dirección pública. Puede ser la dirección propia del equipo, como la
tiene un servidor alquilado. O puede ser la dirección de su router, que pasa el puerto 8765 al equipo.

1. **En el router del equipo remoto**, abra su página web (normalmente `http://192.168.1.1`). Redirija el puerto TCP `8765` a la
   dirección del equipo remoto, como `192.168.1.20`. El menú se llama Port Forwarding, Virtual Servers o NAT.
2. **Busque la dirección pública.** El router la muestra en su página de estado. O abra en el equipo remoto cualquier sitio de
   tipo «cuál es mi IP».
3. **El usuario remoto** inicia `adhoc-remotedesk`, pulsa **2** y permite el programa en el firewall, también para las redes
   públicas.
4. **El programa** pide a un servidor STUN la dirección pública. Después imprime la cadena con esa dirección y la pone en el
   portapapeles.
   Si no llega ninguna respuesta, el programa imprime la cadena con `<public address>` en ella. El usuario remoto pone en su lugar
   la dirección del paso 2: `203.0.113.7:8765/K7QM2XHP9RTA4WZD8CNE-24NDRCK9`.
5. **El usuario remoto** le envía la cadena.
6. **Usted** pulsa **2** en la página y pega la cadena en el campo de su flecha. La página se conecta.

✅ Un servidor con una dirección pública no necesita router. Solo el puerto 8765 debe estar abierto en su firewall.

Si el router del equipo remoto no deja pasar a la página, la página marca el equipo remoto como no alcanzado. Pregunta
`no se alcanzó: ¿está reenviado el puerto en su router?, ¿es pública su dirección?`

![Método 2: el router del equipo remoto no deja pasar a la página, y la página dice qué comprobar](../page-2-broken.svg)

❌ A veces el proveedor no da al router una dirección pública propia (CGNAT). Entonces la dirección de la página del router
difiere de la dirección que muestra «cuál es mi IP», y la redirección no puede funcionar. Use el método ③.

<a id="way-3"></a>

### 3️⃣ Por AdHoc Relay

Use este método cuando tanto el equipo remoto como su dispositivo están detrás de un NAT y nadie puede redirigir un puerto.
Ningún dispositivo necesita una dirección pública ni un puerto redirigido. Ambos solo necesitan llegar a un retransmisor: un
router OpenWrt o un servidor Linux con [AdHoc Relay instalado](https://github.com/AdHoc-Protocol/AdHocRelay#install). El
retransmisor reúne a los dos dispositivos.

**Qué necesita: una cadena del retransmisor.** El propietario del retransmisor da al usuario remoto una cadena con todo lo que
necesita el programa:

- la contraseña del retransmisor, o una clave,
- la dirección del retransmisor,
- el puerto de solicitudes del retransmisor.

Por ejemplo, `Tr7kQ2xZp4Lm9sWd👉router.example.org:40000👉`. En el router, la página de AdHoc Relay copia la cadena: **Ports** y
luego **Copy**. En un equipo Linux, `sudo adhoc-relay lines` la imprime.

El programa acepta cualquier [cadena de AdHoc Relay](https://github.com/AdHoc-Protocol/AdHocRelay#the-lines). La primera forma es
**① Un puerto dado en cada inicio**, para un retransmisor cuya dirección no cambia:

```text
Tr7kQ2xZp4Lm9sWd👉router.example.org:40000👉
```

Con esta cadena, el programa reserva un puerto con la contraseña en cada inicio. Por ello, la cadena que le envía,
`router.example.org:41933/…`, es distinta en cada inicio.

**Un puerto dinámico o un puerto fijo.** El retransmisor da al programa su puerto de encuentro de una de dos maneras:

- **Un puerto dinámico**: la cadena del retransmisor lleva la contraseña del retransmisor. El programa obtiene un puerto nuevo en
  cada inicio, así que el usuario remoto le envía una cadena nueva cada vez.
- **Un puerto fijo**: la cadena del retransmisor lleva la clave de un [puerto fijo](https://github.com/AdHoc-Protocol/AdHocRelay#fixed-ports),
  que da el propietario del retransmisor. El programa obtiene el mismo puerto en cada inicio, así que la cadena sigue siendo la
  misma. Usted se conecta a ese puerto una y otra vez, y siempre llega al mismo equipo.

✅ Use un puerto fijo con el programa [iniciado por Windows como servicio](#start-with-windows). Así puede reiniciar el equipo
remoto y volver a conectar sin nadie allí. Tras el reinicio, el servicio inicia el programa, y la cadena es la misma.

<details>
<summary>Otras formas de la cadena del retransmisor, y sus reglas</summary>

**② Un [puerto fijo](https://github.com/AdHoc-Protocol/AdHocRelay#fixed-ports)**, la misma forma con la clave de ese puerto:

```text
Fx2pL8wNq7Rk3mZa👉router.example.org:40000👉
```

El programa reserva con la clave en el puerto de solicitudes, y el retransmisor responde con el puerto de esa clave. Por ello, la
cadena que el programa le envía, `router.example.org:41000/…`, tiene la misma dirección y el mismo puerto en cada inicio. La clave
de un [usuario](https://github.com/AdHoc-Protocol/AdHocRelay#users) va en el mismo lugar, en vez de la contraseña.

**③ La dirección del retransmisor [cambia](https://github.com/AdHoc-Protocol/AdHocRelay#a-relay-whose-address-changes)**:

```text
Tr7kQ2xZp4Lm9sWd🌐Rk8mP2qLx3Vb7NtY👉198.51.100.9:40000🌐40000👉
```

Aquí 🌐 va después de la contraseña en lugar de 👉. Indica al programa que lea la dirección del retransmisor:

- Entre los signos 🌐: una clave de lectura, 👉, y el retransmisor que guarda la dirección, con su puerto. También puede pegar allí
  tal cual la cadena que dio para este retransmisor el retransmisor de una dirección fija: `✏️Wk3vB9xQm5Tz2Lpe👀Rk8mP2qLx3Vb7NtY👉198.51.100.9:40000`.
  El programa guarda la clave de lectura y el retransmisor, y omite la clave de escritura.
- Después del último 🌐: el puerto de solicitudes del retransmisor, 40000.

💡 Cuando usted da el retransmisor solo por su dirección, el programa muestra esta forma una vez, bajo la cadena que le envía, con
el puerto de solicitudes ya completado.

El programa lee la dirección en 198.51.100.9, puerto 40000. Vuelve a leer la dirección cada 30 segundos y la sigue. Cuando la
cadena nombra varios retransmisores que guardan la dirección, cada uno entre sus signos 🌐, el programa les pregunta por turnos.

La cadena que le envía no cambia cuando cambia la dirección:

```text
🌐Rk8mP2qLx3Vb7NtY👉198.51.100.9:40000🌐41933👉/K7QM2XHP9RTA4WZD8CNE-24NDRCK9
```

En cada conexión, la página lee la dirección en 198.51.100.9 por HTTP y luego se conecta a ella en el puerto 41933. Para ello, el
retransmisor que guarda la dirección debe responder por HTTP: en ese retransmisor, **Settings > Ports > Reads over HTTP**
([A read from a browser](https://github.com/AdHoc-Protocol/AdHocRelay#a-read-from-a-browser)). Está desactivado de forma
predeterminada. El programa hace una lectura por HTTP antes de mostrar la cadena. Cuando ningún retransmisor responde, la cadena
es `<its address now>:41933/…`, y llega una cadena nueva cuando cambia la dirección. El programa le dice cómo conservar una sola
cadena.

Con la clave de un puerto fijo en lugar de la contraseña, el puerto de la cadena es 41000, en cada inicio.

✗ Una página que llega por HTTPS no puede leer por HTTP. Para esa página, el programa muestra una segunda cadena, con la
dirección actual.

**Las reglas de la cadena.** La cadena del retransmisor tiene una sola forma para todos los programas que la aceptan: este
programa, los scripts del servidor de AdHoc Relay y cualquier otro programa. Cada programa lee la cadena de la misma manera:

- Una contraseña o una clave son 16 letras y dígitos.
- El retransmisor es un nombre o una dirección IPv4.
- Un puerto es 1…65535, sin ceros delante. Cuando la cadena no nombra ningún puerto, el puerto es 40000.
- Puede omitir el 👉 del final.
- Puede escribir 👉 y 🌐 como `>` y `@`, tal como se escriben los casos de `lines.tsv`. El programa guarda y muestra los emoji.

Todos los casos están en [`docs/lines.tsv` de AdHoc Relay](https://github.com/AdHoc-Protocol/AdHocRelay/blob/main/docs/lines.tsv).
`host/src/lines.tsv` es una copia de ese archivo, y el programa lee cada caso como indica el archivo. El encuentro en sí proviene
del entorno de ejecución de AdHoc con el que se genera el protocolo (`host/protocol/lib/network/TCP/relay.rs`). Con las mismas
claves, el programa envía al retransmisor los mismos bytes que muestra
[`docs/vectors.tsv`](https://github.com/AdHoc-Protocol/AdHocRelay/blob/main/docs/vectors.tsv).

</details>

**Los pasos:**

1. **El usuario remoto** inicia `adhoc-remotedesk` y pulsa **3**.
2. El programa pregunta a qué lleva el retransmisor. **El usuario remoto** pulsa **1**, AdHoc RemoteDesk. Para **2** (Escritorio
   remoto de Windows) y **3** (otro puerto), vea [El retransmisor para otros servidores](#relay).
3. La primera vez, el programa pide el retransmisor. **El usuario remoto** pega la cadena del retransmisor, tal como la dio su
   propietario.
4. **El programa** muestra una cadena para usted, la pone en el portapapeles y de inmediato le espera.
5. **El usuario remoto** le envía la cadena, con el token incluido, por chat o correo.
6. **Usted** pulsa **3** en la página y pega la cadena completa, tal como llegó, en el campo de su flecha. La página se conecta.

En el paso 3, después de que el usuario remoto pega la cadena del retransmisor, el programa no pregunta nada más. El programa
recuerda la cadena, así que la próxima vez basta con **Enter**. En el paso 4, el programa muestra esto:

```text
 📨 Send this line to whoever connects:
    ╭──────────────────────────────────────────────────────────╮
    │  router.example.org:41933/K7QM2XHP9RTA4WZD8CNE-24NDRCK9  │
    ╰──────────────────────────────────────────────────────────╯
 📋 It is in your clipboard already: just paste it into a message.

 👀 Waiting for whoever connects…
```

Mientras la página se conecta, dibuja el camino de la conexión: hacia arriba hasta el retransmisor por internet, y de nuevo hacia
abajo hasta el equipo remoto:

![Método 3 en la página: la cadena sube al retransmisor por internet y baja de nuevo al equipo remoto](../page-3-connecting.svg)

**Adónde van los datos.** Primero, la página y el programa se encuentran en el retransmisor. Los datos pasan por el retransmisor
en su núcleo, como por un puerto redirigido. Después la página y el programa intentan encontrarse directamente, sin pasar por el
retransmisor. Lo hacen como en el [método ④](#way-4), pero envían sus dos cadenas dentro de la sesión cifrada, de modo que nadie
envía cadenas a mano:

- Cuando se encuentran, la sesión pasa a la vía directa y el retransmisor no lleva nada.
- Cuando no pueden encontrarse, por ejemplo detrás de dos NAT simétricos, la sesión sigue en el retransmisor.
- Cuando hay en curso 2 encuentros de esta página, u 8 encuentros de todas las páginas, el programa no inicia otro, y la sesión
  sigue en el retransmisor.
- Cuando la vía directa se interrumpe, la página se conecta de nuevo por el retransmisor e intenta otra vez la vía directa.
- Mientras la sesión está en la vía directa, el puntero y el sonido pueden ir como datagramas: vea [El canal de
  datagramas](#way-4-datagrams).

La barra de la página muestra la vía actual: **Directa** o **Por retransmisor**.

✅ El usuario remoto envía la cadena en un mensaje privado, porque quien tenga la cadena puede probar el token que lleva.

**Otras formas de dar el retransmisor.** El usuario remoto también puede escribir solo la dirección del retransmisor. Entonces el
programa pide la contraseña o la clave (16 caracteres). Desde una consola o un script, use este comando:

```text
adhoc-remotedesk --relay 'Tr7kQ2xZp4Lm9sWd👉router.example.org:40000👉'
```

Ponga la cadena del retransmisor entre comillas. Sin comillas, un `>` escrito en lugar de 👉 es una redirección del shell. Use
comillas simples en PowerShell y en los shells de Linux y macOS, y comillas dobles en `cmd`.

En el teléfono, pegue la cadena del retransmisor en el campo del retransmisor. La aplicación pasa la contraseña o la clave a su
propio campo.

**Cuánto tiempo funciona la cadena.** La cadena funciona mientras el programa se ejecuta: días o semanas, incluso con nadie en el
equipo remoto. Después de su inicio, el programa no necesita nada más, y nadie necesita pulsar nada allí.

Mientras el programa espera, mantiene un puerto en el retransmisor (reserva el puerto) y lo mantiene abierto con toques
(paquetes pequeños). Después de cada encuentro, el programa vuelve a tocar de inmediato y espera en el mismo puerto. Si la
conexión se interrumpe, la página llama de nuevo a la misma cadena y se encuentra allí con el equipo remoto. Un segundo visor usa
también la misma cadena.

Estas cosas ponen fin a la cadena, o dan una nueva:

- **El programa se detiene, o el equipo remoto se suspende.** El retransmisor mantiene el puerto durante un minuto después del
  último toque (el ajuste Hold de AdHoc Relay, `wait`). Después entrega el puerto a otros. El programa impide por sí mismo que el
  equipo se suspenda, pero una suspensión pedida a mano, o una tapa cerrada, sí lo suspende.
- **El retransmisor se reinicia, o cambia su contraseña.** El programa vuelve a reservar por sí mismo, con el mismo id (8 bytes
  aleatorios que elige al iniciarse). Si el retransmisor no entregó el puerto a nadie más mientras tanto, la cadena sigue. Si lo
  entregó, el programa imprime una cadena nueva.
- **El programa se inicia de nuevo.** Un inicio nuevo obtiene un puerto nuevo, y por tanto una cadena nueva. Pero cuando el
  programa se inicia de nuevo como administrador, reserva con el mismo id y conserva el puerto y la cadena. Con un puerto fijo, la
  cadena también sigue siendo la misma en un inicio nuevo.

Cuando el programa imprime una cadena nueva, también la pone en el portapapeles. El usuario remoto le envía de nuevo la cadena
nueva.

<details>
<summary>Cuándo el programa vuelve a reservar por sí mismo</summary>

Estos cambios no ponen fin a la cadena, porque el programa vuelve a reservar con el mismo id:

- **La dirección del retransmisor cambia**, y la cadena del retransmisor lee la dirección. El programa vuelve a leer la dirección
  cada 30 segundos, reserva en la dirección nueva con el mismo id y obtiene allí el mismo puerto. La cadena con 🌐 sigue siendo la
  misma: la página lee la dirección nueva por sí sola. Una cadena que lleva la dirección dentro cambia: el programa imprime la
  cadena nueva y la pone de nuevo en el portapapeles, y el usuario remoto se la envía de nuevo.
- **La dirección del equipo remoto cambia.** El retransmisor rechaza un toque de una dirección desde la que no se reservó el puerto.
  Entonces el programa vuelve a reservar de inmediato, con el mismo id, y obtiene el mismo puerto.
- **Una reserva periódica.** El programa vuelve a reservar con la frecuencia que indica el retransmisor (cada 30 minutos de forma
  predeterminada). También vuelve a reservar cuando el puerto lo rechaza tres veces seguidas.

</details>

<details>
<summary>Cómo funciona el encuentro, paso a paso</summary>

| Paso | Quién | Qué ocurre |
|:--|:--|:--|
| | El usuario remoto | Inicia `adhoc-remotedesk` y pulsa **3**. La primera vez, pega la cadena del retransmisor: el retransmisor, su contraseña y su dirección en una sola cadena |
| ① | El programa | Reserva un puerto en el puerto de solicitudes del retransmisor. Envía el id de su clave, su propio id (8 bytes aleatorios de este inicio) y 8 bytes de HMAC. La clave calcula el HMAC de los dos id y de la dirección desde la que el retransmisor ve al programa.<br>La clave misma nunca se envía.<br>El retransmisor responde con un puerto que nadie más tiene (`41933` en la cadena), asignado a ese id. O responde con el puerto fijo de la clave.<br>La respuesta indica también con qué frecuencia tocar, cuánto dura un intento de llamada y con qué frecuencia reservar de nuevo. La clave firma la respuesta, y el programa no acepta una respuesta sin esa firma |
| ② | El programa | Imprime la cadena y la pone en el portapapeles |
| ③ | El programa | Toca el puerto cada 20 segundos, incluso mientras llama. Un toque son 16 bytes de HMAC del id, el puerto y la dirección, calculados de nuevo en cada reserva.<br>A partir de entonces, el programa llama al puerto: un intento de hasta 31 segundos tras otro.<br>Llama y toca desde un mismo puerto de origen, en los momentos que dio el retransmisor. Como el programa llama hacia fuera, su propio NAT deja entrar la respuesta.<br>Solo la dirección que tocó puede esperar en el puerto (desde ese puerto de origen, cuando su NAT lo conserva). Un desconocido que encuentre el puerto, o un visor detrás del mismo NAT, nunca ocupa el lugar del programa |
| ④ | El usuario remoto | Le envía la cadena, con el token incluido, por chat o correo |
| ⑤ | Usted | Pulsa **3** en la página y pega la cadena completa, tal como llegó, en el campo de su flecha. La página se conecta |
| ⑥ | El retransmisor | Une los dos intentos en una conexión, en su núcleo. A partir de entonces, pasa los datos como un puerto redirigido |
| ⑦ | La página y el programa | Comprueban la clave y el token, y luego muestran la pantalla: vea [Al conectar](#when-you-connect). El retransmisor no lee nada, porque los datos están cifrados entre la página y el programa |
| ⑧ | La página y el programa | Se envían sus cadenas de WebRTC dentro de la sesión e intentan encontrarse directamente. Cuando se encuentran, la página inicia sesión de nuevo en la vía directa y deja el retransmisor. Cuando no se encuentran, la sesión sigue en el retransmisor |

El [README de AdHoc Relay](https://github.com/AdHoc-Protocol/AdHocRelay#how-it-works) muestra cómo el retransmisor deja pasar la
conexión a través de ambos NAT.

</details>

<details>
<summary>Por qué AdHoc Relay y no un servidor TURN o una VPN</summary>

| | Un servidor TURN o una VPN | AdHoc Relay |
|:--|:--|:--|
| Puertos redirigidos en las casas | Ninguno | Ninguno |
| El video en su camino | Un programa en medio lo recibe y lo vuelve a enviar | El núcleo del retransmisor lo pasa, como un puerto redirigido. Ningún programa se interpone |
| Carga en el punto medio | Alta: cada byte | Como en un puerto redirigido: un registro por conexión, y no se copia nada. Un router débil lleva muchas conexiones |
| Qué necesita el punto medio | Un servidor dimensionado para el tráfico | Un servidor Linux pequeño, o el router OpenWrt de una casa con dirección pública |
| Velocidad | El programa del retransmisor puede ser la parte más lenta | Solo cuenta la red hasta el retransmisor y desde él. Nada espera a un programa |

</details>

<a id="relay"></a>
#### El retransmisor para otros servidores

El retransmisor también puede llevar a otro servidor del equipo remoto o de su red, en lugar de a AdHoc RemoteDesk. Por ejemplo,
puede llevar a Escritorio remoto de Windows, a SSH o a un servidor VNC. Usted se conecta con el programa propio de ese servidor,
no con la página. En el equipo remoto, `adhoc-remotedesk` solo une a quien llega por el retransmisor con ese servidor, y pasa los
bytes sin cambios. La página, el token y la clave de AdHoc RemoteDesk no participan: ese servidor mismo comprueba quién llega.

Después de que el usuario remoto pulsa **3**, el programa pregunta a qué lleva el retransmisor:

```text
 🤝 Use AdHoc Relay as the way to:
    1  🖥️  AdHoc RemoteDesk           the page of AdHoc RemoteDesk, as on the other ways
    2  🪟  Windows Remote Desktop     Remote Desktop Connection ( mstsc ): a long, strong password on the account is a must
    3  🔌  Another port               of this computer or of its network: you type which
```

| Pulsar | A qué lleva | Con qué se conecta usted |
|:--|:--|:--|
| **1** | AdHoc RemoteDesk | La página, como arriba |
| **2** | Escritorio remoto de Windows, en el puerto 3389 del equipo remoto | **Remote Desktop Connection** (`mstsc`) en su equipo.<br>En **Computer**, escriba la cadena que muestra el programa, `router.example.org:41933` |
| **3** | El puerto que escribe el usuario remoto:<br>`22` en el equipo remoto, o `192.168.1.5:5900` en su red | El programa de ese servidor:<br>`ssh -p 41933 router.example.org`, o un visor VNC en `router.example.org:41933` |

Desde una consola o un script, añada `--forward`:

```text
adhoc-remotedesk --relay 'Tr7kQ2xZp4Lm9sWd👉router.example.org:40000👉' --forward 3389
```

Entonces el programa muestra la cadena sin token, `router.example.org:41933`, y espera, como en el método ③. Después de cada
conexión, vuelve a esperar en el mismo puerto, la conexión siguiente o la misma tras una interrupción.

El programa une como máximo 64 conexiones a ese servidor a la vez. Cierra una conexión que llega cuando ya hay 64 unidas, y una
conexión en la que no pasa ningún byte, en ningún sentido, durante los primeros 60 segundos.

Con `adhoc-remotedesk`, los datos de estos servidores siempre pasan por el retransmisor. Los scripts de AdHoc Relay se encuentran
directamente cuando los dos pueden: [AdHoc Relay Server](https://github.com/AdHoc-Protocol/AdHocRelay#any-port-of-the-server) en el
equipo remoto, y [AdHoc Relay Client](https://github.com/AdHoc-Protocol/AdHocRelay#adhoc-relay-client) en el suyo, con el mismo token.

✅ Para **2**, Escritorio remoto debe estar activado: Windows Pro o superior, **Settings > System > Remote Desktop**. Windows Home no
tiene Escritorio remoto: use **1**. Cuando nada responde en el puerto 3389, el programa lo dice al iniciarse.

✅ La cuenta con la que inicia sesión debe tener contraseña, porque Escritorio remoto no deja entrar a ninguna cuenta sin ella.
Hágala larga: vea la advertencia siguiente.

> [!WARNING]
> Dé a la cuenta de Windows una contraseña larga antes de usar **2**. El puerto de encuentro está abierto todo el tiempo que el
> programa espera, y Remote Desktop Connection no puede tocar. Así que quien llame a ese puerto llega al inicio de sesión de
> Windows, como con el puerto 3389 redirigido en un router. Cuente con intentos de adivinarla. Hay programas en internet que
> prueban todos los puertos de todas las direcciones. Cuando un puerto responde como Escritorio remoto, estos programas prueban
> nombres y contraseñas, miles de ellos, día y noche. La contraseña es lo único que los detiene:
>
> - Use para la cuenta una contraseña larga y propia: de 16 caracteres o más, o cuatro o cinco palabras al azar. No la use en
>   ningún otro sitio.
> - No inicie sesión con una cuenta llamada Administrator, admin o user. Esos nombres se prueban primero.
> - Mantenga la cadena en privado, y detenga el programa cuando nadie lo necesite.

AdHoc Relay también bloquea una dirección con más de 5 conexiones cortas (contraseñas rechazadas) en ese puerto
([Guard against guessing](https://github.com/AdHoc-Protocol/AdHocRelay#guard-against-guessing)). Pero la contraseña sigue siendo la
primera defensa.

<a id="way-4"></a>

### 4️⃣ Directa

Use este método cuando ambos equipos están detrás de un NAT y usted no tiene retransmisor. La página y el programa se conectan
directamente, sin nadie en medio. No instala nada, no redirige ningún puerto y no alquila nada.

**En el equipo remoto**, inicie el programa y pulse **4**. Desde una consola o un script, use este comando:

```text
adhoc-remotedesk --direct
```

El número de cadenas que intercambia depende del router del equipo remoto:

| El router del equipo remoto | Cadenas | |
|:--|:--|:--|
| Abre un puerto al programa cuando el programa lo pide, y tiene una dirección pública | Una: `address:port/token`, como en el método ② | [Una cadena](#way-4-one) |
| No abre ningún puerto, o no tiene una dirección pública propia | Dos: `rd1o.…` va al usuario remoto, `rd1a.…` vuelve | [Dos cadenas](#way-4-two) |

El programa lo averigua por sí mismo unos segundos después de iniciarse, y dice de qué caso se trata.

<a id="way-4-one"></a>

#### Una cadena: el router abre un puerto

El programa pide a su router que redirija el puerto 8765 al programa. Es la redirección de puertos del método ②, pero la hace el
programa, no una persona. Los routers aceptan estas solicitudes en tres protocolos, y el programa habla todos ellos: UPnP (lo hablan
la mayoría de los routers domésticos), NAT-PMP y PCP. En los mismos protocolos, el programa pide también UDP en el mismo número de
puerto.

Después el programa comprueba que la dirección del router es pública, sin un NAT del proveedor antes del router. Cuando el router
abrió el puerto y su dirección es pública, el programa muestra la cadena del método ②:

```text
 📨 Send this line to whoever connects:
    ╭──────────────────────────────────────────────────╮
    │  203.0.113.7:8765/K7QM2XHP9RTA4WZD8CNE-24NDRCK9  │
    ╰──────────────────────────────────────────────────╯
 📋 It is in your clipboard already: just paste it into a message.

 🔁 If that line does not connect: paste here the line from the page ( rd1o.… ), then Enter
```

1. **El usuario remoto** le envía esta cadena. El programa ya la puso en el portapapeles, con el token incluido.
2. **Usted** pulsa **2** en la página, porque esta es una cadena del método ②, y pega allí la cadena. La página se conecta.

A partir de aquí, todo es como en el método ②. No use **4** para esta cadena: en **4**, el campo de la respuesta solo aparece
después de que la página crea su propia cadena.

El router mantiene el puerto durante una hora, y mientras el programa se ejecuta, lo pide de nuevo cada media hora:

- Cuando usted cierra el programa (con **Ctrl+C** o su ventana), el programa cierra el puerto.
- Cuando el programa se detiene sin cerrar el puerto, el router suelta el puerto en menos de una hora.
- Un router que solo mantiene puertos de forma permanente conserva el puerto hasta que el router se reinicia.
- Cuando el router da otro puerto después de reiniciarse, el programa imprime la cadena nueva.

✅ Cuando Windows pregunta si `adhoc-remotedesk` puede recibir conexiones, el usuario remoto lo permite, también para las redes
públicas.

✅ Un router que no responde tiene UPnP desactivado. Su página web (normalmente `http://192.168.1.1`) tiene un interruptor para
UPnP, a menudo en Advanced o NAT. O use las dos cadenas, que no necesitan UPnP.

❌ Desde la misma red, la cadena de internet puede no conectar, porque muchos routers no devuelven hacia dentro los paquetes dirigidos a
su propia dirección. En el método ④ el programa no imprime ninguna cadena para esta red, pero también espera el método ①. Así que,
en la misma red, pulse **1** en la página. Después pegue la cadena de internet con dos cambios: la dirección del equipo remoto en
esa red y el puerto 8765. Deje como está la parte después de `/`, por ejemplo `192.168.1.20:8765/K7QM2XHP9RTA4WZD8CNE-24NDRCK9`. El
[método ①](#way-1) muestra cómo encontrar esa dirección.

Cuando el router no abre ningún puerto, o su propia dirección no es pública (hay un NAT del proveedor antes), use las dos cadenas.

<a id="way-4-two"></a>

#### Dos cadenas: la página y el programa se encuentran por WebRTC

La página y el programa se encuentran por WebRTC, como lo hace una videollamada en un navegador. El navegador tiene WebRTC
integrado, y el programa tiene el suyo. Ambos piden a servidores STUN públicos y gratuitos la dirección con la que internet los ve.
Un servidor STUN dice a un equipo solo esta dirección. La pantalla y la entrada van directamente entre la página y el programa.

Usted y el usuario remoto intercambian a mano dos cadenas cortas, por cualquier aplicación de mensajería:

- La cadena de la página `rd1o.…` va de usted al usuario remoto.
- La respuesta del programa `rd1a.…` vuelve a usted, con el token incluido.

1. **El usuario remoto** inicia `adhoc-remotedesk` y pulsa **4**. El programa consulta sus 11 servidores STUN y espera la cadena de
   la página. Cuando el router no abrió ningún puerto, el programa muestra esto:

   ```text
    📥 Paste here the line from the page ( rd1o.… ), then Enter
    💡 On the page: 4, then Make the line - it goes into the clipboard there
   ```

2. **Usted** pulsa **4** en la página y luego **Crear la cadena** en la flecha ①. El navegador consulta a los cuatro servidores STUN
   de la página la dirección de su dispositivo. En la imagen, cada servidor recibe ✓, o se vuelve pálido con ✕.
3. **Usted** envía la cadena de la página `rd1o.…` al usuario remoto, por chat o correo. La página ya puso la cadena en el
   portapapeles. Si el navegador no deja a la página acceder al portapapeles, pulse **Poner en el portapapeles**.

   Entonces la página muestra qué servidores STUN respondieron, su cadena de camino al usuario remoto y la espera de la respuesta:

   ![Método 4 en la página: los servidores STUN respondieron, la página envió su cadena y espera la respuesta](../page-4-waiting.svg)

4. **El usuario remoto** pega su cadena en la ventana del programa y pulsa **Enter**. El programa consulta a los servidores STUN
   que respondieron cuando se inició. Después imprime su respuesta `rd1a.…` con el token incluido, y la pone en el portapapeles.

   A partir de entonces, el programa envía un paquete corto a las direcciones de la página cada segundo. Como resultado, el NAT del
   equipo remoto se abre para esas direcciones y deja pasar a la página.
5. **El usuario remoto** le devuelve la respuesta desde el portapapeles, en un mensaje privado. Hágalo en 15 minutos, porque el
   programa espera a la página durante ese tiempo.
6. **Usted** pega la respuesta en la flecha ②, en la misma página. La página se conecta y espera un minuto el encuentro. Una
   página recargada olvida con qué cadena va la respuesta.
7. **La página y el programa** se encuentran. Después la página comprueba la clave, envía el token y muestra la pantalla (vea
   [Al conectar](#when-you-connect)).

   Para encontrarse, ICE prueba las direcciones de ambas cadenas, par por par, y halla una vía a través de ambos NAT. DTLS cifra
   esta vía y se abre un canal de datos.

La ventana del programa muestra la respuesta y después el encuentro:

```text
 ✅ The answer is ready
 📨 Send this line to whoever connects:
    ╭───────────────────╮
    │  rd1a.ERBmeVBk…   │
    ╰───────────────────╯
 📋 It is in your clipboard already: just paste it into a message.

 🤝 Met the page: straight, through both routers
```

En la página, la conexión está activa. La página y el programa se encontraron directamente, a través de ambos routers, y el equipo
remoto le dejó entrar:

![Método 4 en la página: la página y el programa se encontraron directamente a través de ambos routers, y la conexión está activa](../page-4-alive.svg)

Cada par de cadenas sirve para una conexión. Un segundo visor, o el mismo visor después de que la conexión se interrumpa, crea una
cadena nueva en la página y la envía. El programa lee cadenas en su ventana mientras se ejecuta, y cada cadena recibe su propia
respuesta y su propio encuentro.

Una pérdida breve de la red no termina la sesión, por ejemplo un cambio de Wi-Fi a datos móviles. El programa espera a la página
hasta 20 segundos, y la página espera al programa 15 segundos. Cuando el programa oye de nuevo a la página, desde su nueva
dirección, la sesión continúa. El canal de datos está ajustado para enlaces largos: mantiene más datos en tránsito antes de que la
página los confirme.

Las dos cadenas funcionan también en una misma red, porque la respuesta lleva la dirección del equipo remoto en esa red. Pero el
método ① es más sencillo allí. Con `--direct`, el programa también espera en `--listen` los métodos ① y ② todo el tiempo.
Imprime sus cadenas cuando su router abrió un puerto.

✅ El usuario remoto envía la respuesta en un mensaje privado, porque la respuesta lleva el token.

❌ Un teléfono en una red móvil no puede encontrarse directamente con un router que solo deja entrar lo que él pidió. La red del
teléfono le da un puerto nuevo para cada dirección. El router descarta los paquetes de un puerto al que no escribió.

❌ Dos NAT simétricos tampoco pueden encontrarse directamente.

La página y el programa conocen ambos lados antes de intentar encontrarse:

- La página informa de su red cuando crea su cadena.
- El programa informa de su router cuando se inicia. Lo muestran los servidores STUN que responden desde otra de sus direcciones.
- Después de que usted pega la respuesta, la página dice de inmediato que la página y el programa no se encontrarán.

En estos casos, use el método ③.

<details>
<summary>Qué llevan las dos cadenas</summary>

| Cadena | La crea | Qué contiene | Longitud |
|:--|:--|:--|:--|
| `rd1o.…` | La página, cuando usted pulsa **Crear la cadena** | Las direcciones con las que los servidores STUN vieron su dispositivo<br>El nombre y la contraseña de la página para este encuentro<br>La huella del certificado de la página | Unos 110 caracteres |
| `rd1a.…` | El programa, cuando el usuario remoto pega la cadena de la página | Lo mismo para el programa<br>La dirección del programa en su propia red, y su dirección IPv6 pública cuando tiene una<br>El token | Unos 160 caracteres |

Cada dirección añade unos 10 caracteres.

La cadena de la página no lleva la dirección de su dispositivo en su propia red, porque el navegador oculta esa dirección. Cada
cadena contiene hasta unas pocas direcciones. Los servidores STUN pueden ver un equipo en varias direcciones cuando su tráfico sale
por varias vías (por ejemplo, una VPN para algunos sitios). La página y el programa prueban cada dirección.

</details>

<details>
<summary>Los servidores STUN</summary>

No todos los servidores STUN son accesibles desde todas partes. Google está bloqueado en la China continental, y un servidor en
China puede ser lento en el extranjero o no estar disponible. Por esta razón, la página y el programa consultan cada uno varios
servidores y continúan con los que responden:

| Dónde | El programa consulta | La página consulta |
|:--|:--|:--|
| En todo el mundo | Google, Cloudflare, Twilio, Nextcloud, sipgate | Google, Cloudflare |
| China continental | Xiaomi, Bilibili, Mango TV, Douyu, Tencent | Xiaomi |
| Hong Kong | Amazon (región ap-east-1) | Amazon (región ap-east-1) |

- El programa consulta sus 11 servidores al iniciarse y conserva los que responden, el más cercano primero. En cada encuentro,
  solo vuelve a consultar esos servidores. La dirección con la que internet ve el programa depende del socket, y cada encuentro
  tiene su propio socket.
- La página consulta a sus cuatro servidores al mismo tiempo cada vez que usted pulsa **Crear la cadena**, y los espera 4 segundos
  como máximo. La página tiene menos servidores porque, a partir de cinco servidores, un navegador ralentiza su búsqueda.

</details>

<a id="way-4-datagrams"></a>

#### El canal de datagramas: puntero y sonido

Cuando la sesión usa la vía directa, la página y el programa abren un segundo canal de datos. Este canal lleva datagramas. Un
datagrama es un paquete suelto que la red no vuelve a enviar si se pierde. El canal usa la misma conexión que la sesión, así que
no abre ningún puerto.

**Dónde funciona**

- Funciona en el método ④, y en el método ③ después de que la sesión pasa a la vía directa.
- No funciona a través del retransmisor, ni en el método ① ni en el método ②. Allí, todos los datos van por el flujo.
- El navegador de la página debe admitir canales de datos WebRTC. La página y el programa deben ser de la misma versión.

**Qué lleva.** El canal lleva solo datos que un valor posterior sustituye:

- la posición de su puntero, de la página al equipo remoto,
- la posición del puntero del equipo remoto, del equipo remoto a la página,
- el sonido del equipo remoto, del equipo remoto a la página,
- su micrófono, de la página al equipo remoto.

Todo lo demás se queda en el flujo: los botones y la rueda del ratón, las teclas, el texto, la entrada táctil, el vídeo, el
portapapeles y los archivos. La calidad del vídeo no cambia. El registro de la actividad de archivos no cambia.

**Cómo ayuda.** En un enlace que pierde paquetes, un paquete perdido retrasa en el flujo todos los datos que van detrás. En el
canal de datagramas, un paquete perdido no retrasa nada. El puntero y el sonido se mantienen al día. Cuando se pierde un paquete
de sonido, la página y el programa reconstruyen el sonido de ese paquete, así que el sonido no chasquea. En un enlace que no
pierde paquetes, el canal casi no cambia nada.

**Seguridad**

- El canal va dentro de la misma conexión cifrada que el flujo. Antes de que el canal se abra, la vía directa comprueba la clave
  de cada lado.
- El programa acepta datagramas solo del visor que inició sesión con el token.
- El programa acepta el puntero y el micrófono solo del visor que controla el equipo. `--deny input` y `--deny microphone` se
  aplican a los datagramas igual que al flujo.
- El programa limita el número y el tamaño de los datagramas de un visor. Descarta los datagramas que superan el límite, y el
  flujo no se ve afectado.
- El programa descarta un datagrama que no es válido, y la sesión continúa.

**Cuando el canal no está abierto.** La sesión siempre funciona por el flujo, y el canal es un añadido. Cuando el canal no está
abierto, se cierra o el otro lado no lo admite, el puntero y el sonido van por el flujo. Usted no ve ningún error.

**Qué ve usted.** La línea de estadísticas de la pantalla, en la página, termina con `puntero y sonido: datagramas` o
`puntero y sonido: flujo`. La línea muestra esto solo cuando la sesión usa la vía directa. La ventana del programa muestra una
línea cuando el canal se abre y otra cuando se cierra:

```text
 📡 El puntero y el sonido van ahora como datagramas, fuera del flujo: un paquete perdido ya no los retiene
 📡 El canal de datagramas se cerró ( 1200 enviados, 1196 recibidos, 4 descartados ): el puntero y el sonido vuelven a ir por el flujo
```

**Ajustes y coste.** No hace falta ningún ajuste, y el canal no necesita ningún puerto. El canal se inicia solo. Cuando el puntero
no se mueve y no suena nada, el canal no usa CPU ni red, y no tiene ningún temporizador. Para el puntero y el sonido juntos, usa
menos de 30 KB por segundo, y nada del ancho de banda del flujo.

<a id="when-you-connect"></a>
## Al conectar

Los mismos pasos ocurren en todos los métodos. La imagen los muestra en orden: la conexión se cifra, el equipo remoto demuestra su
clave, la página envía el token y llega la pantalla:

![Al conectar: la conexión se cifra, el equipo remoto demuestra su clave, la página envía el token y llega la pantalla](../connect.svg)

La cadena lleva una comprobación de la clave del equipo remoto. La comprobación son los 8 caracteres después del token y de `-`, y
estos caracteres son los primeros 40 bits del SHA-256 de la clave.

En el protocolo de enlace, el equipo remoto demuestra su clave, y la página compara esta clave con la comprobación antes de enviar
el token. Si otro equipo responde en esa dirección, su clave no coincide y no recibe el token. Entonces la página dice
`No es el equipo de la cadena`, y la imagen lo muestra en el equipo remoto.

Usted no compara nada a mano. La cadena es la prueba, porque el usuario remoto se la envió.

Si escribe a mano una cadena sin la comprobación, la página guarda la clave que vio primero en esa dirección. Después, la página
rechaza otra clave en esa dirección. Si el equipo remoto recibió una clave nueva a propósito (un `host.key` nuevo), pulse una vez
**Olvidar la clave de este equipo**. Una cadena con la comprobación no necesita este paso, porque la cadena indica la clave nueva.

<a id="your-computers"></a>

## Sus equipos

La página guarda los equipos a los que se conectó, cada uno con un nombre que usted le da, como **Laptop de mamá** u **Office**.
La lista está en la parte superior de la página, encima de los cuatro métodos. Pulse un nombre para conectar: la página usa el método y
la cadena propios de ese equipo.

| Qué | Cómo |
|:--|:--|
| Añadir un equipo | Pulse **📷 Escanear** en el campo de la cadena y apunte el teléfono al código QR de la ventana del programa.<br>La página pregunta **¿Qué equipo es?**. Escriba un nombre nuevo, o pulse un nombre que ya tenga.<br>Cuando la cadena tiene una dirección que ya está en la lista, la página ofrece el nombre de esa dirección |
| Darle su cadena nueva | La cadena cambia después de un [token nuevo](#new-token), y en cada inicio en el método ③ con un puerto dinámico.<br>Pulse **📷 Actualizar** en el equipo y lea de nuevo el código QR: el mismo nombre recibe la cadena nueva.<br>O escanee con **📷 Escanear** y pulse el nombre del equipo |
| Ver su cadena | **Cadena** muestra la cadena bajo el nombre y la vuelve a ocultar |
| Llevarla a su equipo | Pulse **Copiar**, o **Enviar** en un teléfono (a una aplicación de mensajería o al correo).<br>En su equipo, pegue la cadena en la página de allí |
| Activarlo | **⏰ Activar**: otro equipo de su red, conectado y controlado ahora desde esta página, le envía la señal de Wake-on-LAN.<br>El botón aparece para un equipo que informó de su tarjeta de red cuando usted se conectó a él |
| Darle otro nombre | ✎ |
| Olvidarlo | ✕ |

✅ Para activar un equipo, active Wake-on-LAN en su tarjeta de red en dos lugares. Uno es su BIOS o UEFI. El otro es el controlador
de la tarjeta en Windows: **Power Management**, **Allow this device to wake the computer**. Un equipo con cable se activa con más
seguridad que uno con Wi-Fi.

La página también guarda una cadena que usted pega a mano, después de que el equipo remoto le deja entrar. La página la guarda con
el nombre que dice el equipo remoto, y ✎ le da su nombre. La respuesta `rd1a.…` del método ④ es solo para un encuentro. Cuando
escanea la respuesta, va a su campo y se conecta, pero la página no la guarda.

La página guarda 20 equipos, el último usado primero, en el navegador en el que abre la página. Otro navegador u otro dispositivo
tiene su propia lista.

**📷 Escanear** muestra la cámara en la página cuando el navegador lo permite:

- Una página abierta desde la carpeta Descargas de un teléfono no obtiene cámara. Entonces **📷 Escanear** abre la aplicación de
  cámara del teléfono. Usted toma una foto del código, y la página lee el código de la foto.
- En un equipo sin cámara, **📷 Escanear** pide una imagen, como una captura de pantalla de la ventana del programa.

El lector de códigos del propio navegador lee el código cuando el navegador tiene uno (Chrome en Android). Si no, la página lee el
código por sí misma.

### El idioma de la página

La página habla diez idiomas: inglés, chino simplificado (简体中文), chino tradicional (繁體中文), japonés (日本語), coreano (한국어),
alemán (Deutsch), francés (Français), español (Español), portugués (Português) e italiano (Italiano). Toma el idioma de su
navegador. Cuando el idioma del navegador no es uno de estos, la página habla inglés. Los mismos diez idiomas se usan para esta
guía: vea la lista de idiomas en la parte superior.

Para cambiar el idioma, use la lista de la parte superior derecha de la página. En una sesión, pulse ⋯ en la
barra: la lista está al final del menú ⋯. La página guarda su elección en el navegador. La página de inicio cambia de inmediato. Un
equipo que ya está abierto cambia de idioma cuando usted se conecta a él de nuevo.

La página no traduce lo que viene del equipo remoto: los nombres de archivos y carpetas, el nombre del equipo y los mensajes del
navegador. La imagen de la consola del programa en el diagrama sigue en inglés.

### El idioma del programa

El programa y la app de Android hablan los mismos diez idiomas que la página. El programa toma el idioma del sistema. La app toma
el idioma del teléfono, o el idioma que usted elige para la app en los ajustes de Android. Cuando el idioma del sistema no es uno
de los diez, el programa habla inglés.

Para cambiar el idioma del programa, pulse **6** en la primera pregunta y elija un idioma de la lista. El programa guarda su
elección en `adhoc-remotedesk.settings`. Desde una consola o un script, use `--lang <code>` (vea [Opciones del programa](#program-options)).
Las líneas de la [actividad de archivos](#file-activity) siguen en inglés en todos los idiomas, porque otros programas pueden leerlas.

<a id="in-a-session"></a>
## En una sesión

Durante una sesión, la barra de la página queda sobre la parte superior de la pantalla del equipo remoto. Para ocultar la barra y
ver toda la pantalla, tire de la barra hacia arriba por su asa, o pulse el asa. El asa es la pestaña corta con tres líneas bajo la
barra. Tire del asa o púlsela de nuevo para recuperar la barra. La página recuerda dónde dejó la barra.

A la izquierda de la barra se ve:

- un punto: verde cuando usted controla, azul cuando mira, amarillo cuando la página vuelve a conectar
- un punto pequeño para el enlace de video: verde (**Enlace de video: bueno**), ámbar (**Enlace de video: lento**) o rojo
  (**Enlace de video: débil**). Pase el mouse sobre él para leer las palabras
- el nombre del equipo
- la vía de la sesión: **Directa**, o **Por retransmisor** en el método ③ hasta que la página y el programa se encuentran directamente
- quién mira y quién controla
- **Tomar el control**, cuando usted solo mira

A la derecha están los botones, cada uno con un icono. Pase el mouse sobre un botón para ver una pista con lo que hace:

| Botón | Qué hace |
|:--|:--|
| ◁ ○ □ | Solo en un teléfono: los botones Atrás, Inicio y Aplicaciones recientes del teléfono |
| ⌨ | Solo en un dispositivo con pantalla táctil: muestra u oculta el teclado en pantalla.<br>Un toque en la pantalla no abre el teclado |
| ✏️ | Su mouse o su dedo dibuja sobre la pantalla del equipo remoto y no lo controla (vea [Dibujar sobre la pantalla](#drawing-over-the-screen)).<br>Mientras dibujar está activado, ➚ dibuja flechas, y el botón redondo cambia el color |
| 🔊 | Activa o desactiva en su dispositivo el sonido del equipo remoto.<br>Desactivado al conectar |
| 🎤 | Reproduce su micrófono por los altavoces del equipo remoto.<br>Desactivado al conectar |
| ⬆ | Envía archivos de su dispositivo a la carpeta Descargas del equipo remoto.<br>También puede soltar archivos y carpetas en la pantalla (vea [Archivos arrastrando y soltando](#files-by-drag-and-drop)) |
| ⬇ | El usuario remoto elige un archivo y la página lo guarda en su dispositivo.<br>Con una carpeta de recepción (vea más abajo) la página lo escribe allí |
| 📁 | Abre el panel de archivos: los discos y las carpetas del equipo remoto (vea [El panel de archivos](#the-file-panel)).<br>Solo lo ve el visor que controla, y solo cuando el usuario remoto activa **Browse** |
| **Completa / 1:1 / %** | Cómo se ajusta la pantalla remota a su ventana: la pantalla completa, 1:1, o su zoom en porcentaje.<br>Vea la lista bajo esta tabla |
| ⛶ | Pantalla completa.<br>**Alt+Tab**, la tecla de Windows y otras teclas del sistema también van al equipo remoto |
| ⋯ | El botón de los tres puntos. Abre el menú de los ajustes que usted cambia solo de vez en cuando (vea más abajo) |
| Enchufe rojo | Desconecta |

El botón **Completa / 1:1 / %** y la vista:

- **Completa**: la pantalla del equipo remoto cabe en su ventana.
- **1:1**: un píxel de la pantalla remota es un píxel de su pantalla, y el texto es tan grande como en el equipo remoto. Use esta
  vista para ver una pantalla grande desde una pequeña. Mueva el puntero o un dedo a un borde de la ventana, y la vista se mueve en
  esa dirección.
- **%**: su zoom. Separe o junte dos dedos para ampliar la vista alrededor del punto que hay entre ellos, como en AnyDesk. Entonces
  el botón muestra el zoom en porcentaje.
- Dos dedos que se mueven juntos desplazan una vista ampliada o una vista 1:1. Cuando se ve la pantalla completa, desplazan el
  contenido en el equipo remoto.
- En un trackpad, un gesto de pellizco amplía la vista como lo hacen dos dedos.
- Pulse el botón para alternar entre **Completa** y **1:1**. Cuando lo pulsa después de un zoom, vuelve a ver la pantalla completa.
- Cuando cambia la densidad de píxeles de su ventana (el zoom del navegador, o la ventana pasa a otra pantalla), la vista 1:1
  y **Ajustar** la siguen.
- La página recuerda Completa y 1:1 para la próxima vez.

El menú ⋯:

| Elemento | Qué hace |
|:--|:--|
| Los números de arriba | El tamaño del fotograma, los fotogramas por segundo, la velocidad de la red y cuánto tardan la captura, la codificación y la decodificación |
| La lista de pantallas | Muestra otra pantalla del equipo remoto.<br>La pantalla en la que trabaja el usuario remoto está marcada |
| **Ajustar** | La resolución del equipo remoto sigue el tamaño de su ventana.<br>Cuando lo desactiva o se va, la resolución vuelve a la que era |
| **Auto · 60 fps** | Fija el máximo de fotogramas por segundo que envía el equipo remoto.<br>Cada pulsación lo cambia: **30 fps**, luego **60 fps**, luego **Auto** de nuevo.<br>**Auto** sigue la frecuencia de actualización de su pantalla, hasta 120.<br>Más fotogramas son más fluidos, pero consumen más de la red y del equipo remoto.<br>La página recuerda la elección |
| **Datos: auto** | Fija lo máximo que puede usar el video de su red.<br>Cada pulsación lo cambia: **Datos: hasta 8 Mbit/s**, luego 4, 2 y 1 Mbit/s, luego **Datos: auto** de nuevo.<br>En **auto**, el programa sigue por sí mismo la velocidad de su red.<br>La página recuerda la elección |
| **Tomar selección** | Toma los archivos seleccionados en un administrador de archivos del equipo remoto, como el Explorador. Selecciónelos allí primero.<br>El punto es donde estuvo su puntero por última vez sobre la pantalla. Los archivos llegan como los archivos que copió el usuario remoto: vea **Guardar aquí** más abajo.<br>Cuando no hay nada seleccionado allí, la barra dice **No hay nada seleccionado en el equipo remoto**.<br>Solo el visor que controla ve este elemento |
| **Capturar archivos** | Permite que el usuario remoto le envíe archivos arrastrando y soltando. Se muestra un cuadro pequeño en la parte inferior derecha de la pantalla del equipo remoto. El usuario remoto arrastra allí archivos desde una ventana al cuadro, y llegan a su dispositivo. El cuadro permanece para más archivos hasta que usted pulsa de nuevo el elemento: entonces dice **Dejar de capturar**.<br>El cuadro funciona cuando el programa se ejecuta en la sesión del usuario que está allí. Solo el visor que controla ve este elemento, y solo cuando el usuario remoto permite que los archivos y el portapapeles salgan |
| **Carpeta de recepción: ninguna** | Elige una carpeta de su dispositivo para los archivos que envía el equipo remoto. Entonces el elemento muestra el nombre de la carpeta después de **Carpeta de recepción:** (vea [Archivos arrastrando y soltando](#files-by-drag-and-drop)).<br>**No usar la carpeta de recepción** olvida la carpeta. Solo Chrome y Edge en un equipo |
| **Intercambiar Ctrl y Cmd** | Solo en un Mac. Cmd envía Ctrl al equipo remoto, y Ctrl envía la tecla Windows. Úselo con un equipo remoto con Windows o Linux, para que Cmd+C copie allí.<br>La página recuerda la elección |
| **Bloquear puntero** | Su mouse mueve el puntero del equipo remoto sin límites, para juegos y 3D.<br>**Esc** libera el puntero |
| **Pedir permisos de admin.** | En Windows, se pide al usuario remoto que confirme.<br>Entonces también puede trabajar en programas que se ejecutan como administrador |
| **Ctrl+Alt+Del** | Envía Ctrl+Alt+Del: el teclado de su dispositivo no puede, porque su propio sistema lo toma.<br>En Windows funciona cuando el programa se ejecuta como servicio ([Iniciar con Windows](#start-with-windows)) |
| **Privacidad: desactivada / activada** | Windows: la pantalla del equipo remoto se pone en negro para quien esté allí, y su propio mouse y teclado no hacen nada. Usted sigue viéndolo y controlándolo.<br>Se desactiva cuando usted se va o cuando otro visor toma el control |
| **Reiniciar el equipo** | El equipo remoto se reinicia después de que usted confirma. Se pierde el trabajo sin guardar de sus programas.<br>Cuando el programa se ejecuta como servicio, la página espera hasta 10 minutos y vuelve a conectar |

El menú ofrece solo lo que el usuario remoto permite hacer a los visores ([Ajustes del programa](#settings-of-the-program)).

**El códec.** El equipo remoto envía video H.265 cuando su hardware gráfico codifica H.265 y su navegador lo decodifica. Si no,
envía H.264. Usted no elige: el programa y la página se ponen de acuerdo por sí solos. Cuando varios visores miran una misma
pantalla, todos reciben el códec que todos ellos decodifican.

En una pantalla estrecha, como la de un teléfono, la barra no tiene espacio para los botones de archivos y el botón de pantalla
completa. Estos botones también están en el menú ⋯, y el nombre del equipo está en la pista del punto.

También:

- **Teclado.** Se aplica la distribución de teclado del equipo remoto, como si su teclado estuviera conectado al equipo remoto.
- **Portapapeles.** El texto y las imágenes copiados van en ambos sentidos. Una imagen va como PNG, hasta 16 MB. Copie una imagen
  en su dispositivo y pulse **Ctrl+V** en la página. La imagen va al portapapeles del equipo remoto y se pega allí donde está el
  foco. El navegador pide una vez permiso para leer el portapapeles.
- **Archivos por el portapapeles, al equipo remoto.** Copie archivos o carpetas en el administrador de archivos de su dispositivo y
  pulse **Ctrl+V** en la página. Van al portapapeles del equipo remoto. Después el pegado los coloca donde está el foco allí, como
  una carpeta del Explorador o un mensaje de una aplicación de mensajería.
- **Archivos por el portapapeles, desde el equipo remoto.** Cuando el usuario remoto copia archivos allí, la barra dice cuántos y
  muestra **Guardar aquí**. Con una carpeta de recepción, los archivos van allí de inmediato. Sin ella, pulse **Guardar aquí** y
  elija una carpeta: los archivos van allí, con sus carpetas. Un navegador que no puede escribir en una carpeta los descarga uno por
  uno. Un nombre que ya está en uso recibe un número, como en la carpeta de recepción: un archivo guardado nunca reemplaza a otro.
- **Tacto.** Hasta diez dedos en Windows y en Linux con Wayland.
- **Reconexión.** Cuando la conexión se interrumpe, la página lo intenta 10 veces. El primer intento llega a los 0,4 segundos, y
  los siguientes llegan con 2, 4, 8, 16 y luego 30 segundos de intervalo. Cuando vuelve la red, la página lo intenta de inmediato.
  Mientras la pestaña está oculta, la página no lo intenta: lo intenta cuando usted muestra la pestaña. Después de un reinicio que
  usted pidió, lo intenta cada 10 segundos durante 10 minutos.
- **Pestaña oculta.** Mientras la página está en una pestaña en segundo plano o en una ventana minimizada, el equipo remoto no
  envía video y no gasta nada en ello. La imagen vuelve cuando usted regresa.
- **Red lenta.** La imagen se vuelve más tosca en lugar de retrasarse. El equipo remoto baja la calidad cuando la red se queda atrás
  y la sube de nuevo cuando la red sigue el ritmo. Cuando un visor que está solo deja de confirmar las imágenes durante un rato,
  el programa descarta las imágenes que esperan y envía una imagen entera nueva.
- **Red débil.** Cuando el enlace de video sigue débil durante unos segundos, la barra dice `La red parece débil: la imagen puede
  ir con retraso.` una vez en una sesión. Un botón a su lado, como **Limitar los datos a 4 Mbit/s**, fija el límite de datos un
  escalón más bajo (vea **Datos** en el menú ⋯).
- **Una imagen congelada.** La página vigila el decodificador de video de su navegador. Cuando el decodificador se congela o
  falla, la página crea uno nuevo. Cuando falla una y otra vez, la página vuelve a conectar y se lo dice en la barra. Cuando falla
  H.265, la página vuelve a conectar y pide solo H.264, y se lo dice en la barra. Mantiene esta elección para ese equipo hasta que
  usted cierra la pestaña.
- **Pantalla encendida.** Mientras una sesión está activa y usted ve la página, la pantalla de su dispositivo se mantiene
  encendida. La página se lo pide al navegador, sea cual sea el ajuste de batería del teléfono.
- **Teclado de Mac.** Una tecla que usted pulsa con **Cmd** se suelta con **Cmd**, así que ninguna tecla queda pulsada en el equipo
  remoto.

<a id="files-by-drag-and-drop"></a>

### Archivos arrastrando y soltando

**Al equipo remoto.** Arrastre archivos y carpetas desde su administrador de archivos y suéltelos en la pantalla. Una carpeta va con
todos sus archivos y sus carpetas, hasta 100 000 archivos en una sola vez. El primer archivo tiene cualquier tamaño. Un archivo siguiente va solo mientras
todos los archivos de esa vez suman 1 TiB o menos. Cuando una carpeta no tiene archivos, no va nada de ella.
Solo el visor que controla puede soltar archivos, y solo cuando el usuario remoto permite que los archivos entren.

- **El puntero sigue su mano.** Mientras arrastra, el puntero del equipo remoto se mueve con el suyo. Cerca de su puntero, una
  etiqueta dice adónde van los archivos:
  - **Copiar en** y un nombre: la carpeta de la ventana del Explorador, o el escritorio, que está bajo el puntero.
  - **Copiar en Descargas**: la carpeta Descargas del equipo remoto.
  - **Copiar en Descargas** y el nombre de un programa entre paréntesis, luego **no admite soltar**: hay un programa bajo el
    puntero, y los archivos van a Descargas.
  - Sin etiqueta: allí no se puede soltar nada.
- **Dónde llegan los archivos.** En Windows, los archivos van a la carpeta que está bajo el puntero cuando los suelta. En todos los
  demás casos van a la carpeta Descargas. Un archivo nunca reemplaza a otro: el nuevo recibe un nombre como `report (2).txt`.

**Desde el equipo remoto.** La página guarda lo que envía el equipo remoto de una de dos maneras:

- **Con una carpeta de recepción.** En el menú ⋯, pulse **Carpeta de recepción: ninguna** y elija una carpeta de su dispositivo, una
  sola vez. La página conserva la carpeta, y el elemento del menú muestra su nombre. Entonces la página escribe cada archivo en la
  carpeta por partes, y no guarda ninguna copia en la memoria, así que un archivo grande no es un problema. Una carpeta del equipo
  remoto conserva sus carpetas. Un nombre que ya está en uso recibe un número: `report (2).txt`. Una transferencia que falla o que
  usted cancela no deja ninguna parte del archivo.
  Cuando vuelve a conectar, el navegador puede pedirle que permita escribir en la carpeta. Entonces el elemento dice
  **(pulse para permitir)**. La página lo pide en su primera pulsación o tecla en la página, o pulse el elemento.
- **Sin una carpeta de recepción.** La página reúne el archivo en la memoria y el navegador lo descarga. **Guardar aquí** pide una
  carpeta cada vez.

La página acepta un archivo del equipo remoto solo si usted pidió archivos: con un botón, en el panel de archivos, con un pegado o con
**Capturar archivos** activado. Un archivo que llega sin que se pida se descarta. Un archivo que tiene más bytes de los que dijo el equipo remoto
falla, y los demás archivos siguen.

La página depura cada nombre que envía el equipo remoto antes de guardar el archivo, con una carpeta de recepción o sin ella: quita `\`, `:`,
los caracteres de control, los caracteres que invierten el texto y los caracteres sin ancho, acorta un nombre a 240 caracteres, y rechaza `.` y `..`
en una ruta y una ruta de más de 32 carpetas de profundidad.

**Grupos de archivos.** Los archivos de una sola acción de soltar, de un pegado o de una carpeta van como un grupo. Van uno tras otro, y
la página no espera la respuesta a cada archivo. Hasta 64 archivos y 64 MiB esperan una respuesta a la vez. El equipo remoto
responde en el orden de los archivos. Un archivo que falla solo falla él, y los demás archivos continúan.

Mientras va un grupo, la línea de la barra dice **Archivo 3 de 12** con el nombre y el porcentaje. También muestra el tamaño del
grupo y el número de archivos con error. Después de 2 segundos, muestra también la velocidad y el tiempo restante. Cuando nada se
mueve durante 10 segundos, la línea lo dice. Al final, la línea dice, por ejemplo, **Se guardaron 11 archivos, 1 con error:** y da
el nombre y el motivo de los primeros archivos con error (tres como máximo). **Cancelar** en la barra detiene el grupo y quita el
archivo a medias.

Una transferencia no puede empezar mientras va otra. Entonces la página rechaza lo que usted suelta, y la barra dice **Espere: hay un
archivo en camino.** Una carpeta que envía el equipo remoto llega también como un grupo. El grupo termina cuando el programa dice
que envió el último archivo.

<a id="the-file-panel"></a>

### El panel de archivos

El panel de archivos es un cajón a la izquierda de la página. Muestra los discos y las carpetas del equipo remoto como lo hace un
administrador de archivos. Usted abre allí una carpeta, y los archivos que suelta van exactamente a esa carpeta. No se adivina
nada a partir de lo que hay bajo el puntero en la pantalla.

El botón 📁, o **Archivos** en el menú ⋯, abre el panel. El botón solo aparece cuando el usuario remoto activó **Browse** (vea
[Ajustes del programa](#settings-of-the-program)), cuando los archivos están permitidos y cuando usted controla el equipo. Pulse el
botón **×** o **Esc** para cerrar el panel. El panel permanece abierto o cerrado hasta que termina la sesión. En una página
estrecha, el panel ocupa todo el ancho. Mientras el panel tiene el foco, sus teclas van al panel y no al equipo remoto. Pulse la
pantalla para enviar de nuevo las teclas al equipo.

- **El primer nivel.** El panel muestra los accesos directos (Desktop, Downloads, Documents, Pictures) y los discos. Un disco
  muestra su etiqueta y una barra con su espacio libre y total.
- **Moverse.** Pulse un nombre una vez para seleccionarlo, y púlselo dos veces, o pulse **Enter**, para abrir una carpeta.
  **Backspace** o el botón ↑ sube una carpeta, y ← vuelve atrás. La ruta sobre la lista es una fila de nombres: pulse uno para
  saltar allí. Pulse la parte vacía de la ruta, o **Ctrl+L**, para escribir una ruta. Las teclas de flecha, **Home**, **End**, y
  **Page Up** y **Page Down** mueven la selección. Una letra salta al siguiente nombre que empieza con ella. **Ctrl** y **Shift**
  seleccionan más de un nombre; **Ctrl+A** los selecciona todos. ⟳ o **F5** vuelve a leer la carpeta.
- **Carpetas largas.** El panel pide 500 nombres a la vez y pide la parte siguiente cuando usted se desplaza hasta el final.
- **Dos vistas.** El interruptor de la parte superior derecha del panel elige la vista. **Vista compacta** muestra un icono y un nombre, en columnas que van de arriba abajo y luego hacia la derecha, como la vista Lista del Explorador de archivos. **Vista de tabla** muestra el nombre, el tamaño y la fecha. La página recuerda su elección.
- **Archivos ocultos.** Los archivos ocultos solo se muestran cuando **Mostrar archivos ocultos** está activado. Al principio está
  desactivado.
- **Vínculos.** Un vínculo, una unión (junction) u otro punto de reanálisis se muestra con su propio icono. El panel nunca lo abre,
  y el equipo remoto nunca lo sigue.
- **Nueva carpeta.** **Nueva carpeta** pide un nombre y crea la carpeta en la carpeta abierta. Un nombre tiene una sola parte: no
  tiene `/` ni `\`.
- **Cargar.** Suelte archivos y carpetas sobre una carpeta de la lista: los archivos van a esa carpeta. Suéltelos en la parte vacía de la lista: van a la
  carpeta abierta. La carpeta bajo su mano tiene un marco, y una etiqueta dice **Copiar en** y su nombre. **Cargar archivos** y
  **Cargar carpeta** envían a la carpeta abierta. Una carpeta va con todos sus archivos y sus carpetas, como en la pantalla. El primer nivel no
  tiene carpeta abierta: suelte sobre un disco o un acceso directo allí. El panel muestra cada archivo a medida que va. Cuando termina la transferencia, se vuelve a leer la lista.
  Cuando el equipo remoto no puede aceptar los archivos en la carpeta, el panel lo dice, y no va ningún archivo.
- **Descargar.** Seleccione archivos y carpetas y pulse **Descargar**, o pulse dos veces un archivo. El equipo remoto los envía uno tras
  otro, y la página los guarda como guarda los demás archivos del equipo (vea [Archivos arrastrando y soltando](#files-by-drag-and-drop)).
  La primera vez, la página le pide que elija una carpeta de recepción. Una carpeta del equipo remoto llega con sus carpetas. No puede iniciar otra transferencia mientras llegan archivos.
  Un disco y un vínculo no se pueden descargar.
  También puede arrastrar los nombres seleccionados y soltarlos fuera de la página, en su escritorio o en una ventana de carpeta. Esto hace lo mismo que **Descargar**.
  El navegador solo puede pedir la carpeta de recepción poco después de una pulsación. Cuando no lo hace, la página dice que pulse **Descargar**.
- **Cambios en el equipo remoto.** Esta parte solo funciona cuando el usuario remoto activó **Browse** y **Change** (`--allow modify`).
  Entonces aparece una segunda fila de botones: **Cambiar nombre**, **Eliminar**, **Cortar**, **Copiar** y **Pegar**. Actúan sobre los nombres seleccionados. El
  panel hace un cambio a la vez, y vuelve a leer la carpeta después de cada uno. La barra muestra el resultado, como **Se eliminaron 3 elementos**,
  o **2 completados, 1 con error:** con el nombre del primer elemento que falló y el motivo. Un disco, un vínculo y un nombre con un carácter de reemplazo
  no se pueden cambiar.
  - **Cambiar nombre (F2).** El nombre se convierte en un campo, con el nombre sin su extensión seleccionado. **Enter** acepta y **Esc** cancela.
    El panel comprueba el nombre nuevo de inmediato, con las reglas del sistema remoto: sin `/` ni `\`, sin caracteres de control, que no sea `.` ni `..`,
    255 caracteres como máximo. En Windows hay más reglas: ninguno de `<>:"|?*`, sin punto ni espacio al final, sin nombre de dispositivo como `CON`.
    Un nombre que ya existe se rechaza.
  - **Eliminar (Del).** El panel pregunta primero, con la cantidad y los primeros nombres. **Cancelar** tiene el foco. **Mover a la papelera** envía los
    elementos a la papelera del usuario remoto, que puede restaurarlos allí. No se elimina nada definitivamente. Cuando la papelera no puede aceptar un elemento,
    este se queda, y el panel lo dice. Un teléfono no tiene papelera, así que el panel dice que los archivos no se pueden eliminar desde la página.
  - **Cortar, Copiar y Pegar (Ctrl+X, Ctrl+C, Ctrl+V).** Los nombres se guardan en la página, no en el portapapeles de su dispositivo ni del
    equipo remoto, y se olvidan cuando termina la sesión. Un nombre cortado se muestra atenuado. **Pegar** coloca los elementos en la carpeta
    abierta, o en la carpeta que usted seleccionó, cuando seleccionó una sola carpeta. Una carpeta no puede ir dentro de sí misma.
  - **Arrastrar.** Arrastre un nombre, o los nombres seleccionados, sobre una carpeta de la lista o sobre un nombre de la ruta para moverlos allí. Mantenga pulsada
    **Ctrl** para copiar. El destino tiene un marco, y una etiqueta dice **Mover** o **Copiar**. Esto no es soltar archivos de su dispositivo: eso los carga.
  - **Límites.** El panel envía hasta 256 nombres a la vez. Un nombre que está en la carpeta de destino nunca se sobrescribe: ese elemento falla
    con **ya existe**. El equipo remoto nunca modifica algunos lugares, como la raíz de un disco, las carpetas del sistema y
    la carpeta del propio programa. El panel dice que un elemento así está protegido.
- **Cuando falla.** El panel lo dice con palabras: no existe esa carpeta, no lo permite el sistema del equipo remoto, no es una carpeta,
  se rechaza la ruta, el usuario remoto no lo permitió, el equipo remoto está ocupado, o no respondió en 10 segundos.
  **Reintentar** vuelve a pedirlo.

Un nombre que el equipo remoto no pudo aceptar tal como es (caracteres de control, o más de 255 caracteres) se muestra con un
carácter de reemplazo y una línea que lo tacha. El panel no hace nada con él.

<a id="drawing-over-the-screen"></a>
### Dibujar sobre la pantalla

Para mostrar al usuario remoto dónde tocar o qué campo rellenar, dibuje en la pantalla remota en lugar de explicarlo. Pulse **✏️** en la
barra. Mientras dibujar está activado, su mouse o su dedo dibuja, y el equipo remoto no recibe ninguna entrada.

| Usted | El usuario remoto ve |
| --- | --- |
| Dibuja una línea | La línea, sobre todas las ventanas, mientras usted la dibuja |
| Toca o hace clic | Un anillo que se expande en ese punto, que dice «aquí» |
| **➚ Flecha** activada, y luego dibuja | Una flecha desde donde usted empezó hasta donde suelta |
| **●** | Cambia el color: rojo, amarillo, verde, azul |

Cada marca permanece un momento y se desvanece sola en unos 2,5 segundos. Las marcas dejan pasar el mouse y los toques, así que el
usuario remoto sigue trabajando debajo de ellas. Usted ve las marcas en la imagen tal como las ve el usuario remoto. Todos los
visores pueden dibujar, no solo el visor que controla.

Para dar al usuario remoto un valor que escribir, use el portapapeles. Copie el valor en su dispositivo y pulse **Ctrl+V** en la
página. Después el usuario remoto pega el valor en el campo que muestra la marca.

| Equipo remoto | Las marcas |
| --- | --- |
| Windows, macOS | Se muestran sobre todo lo demás |
| Linux con X11 | Se muestran cuando hay un compositor en ejecución (GNOME, KDE y la mayoría de los escritorios tienen uno) |
| Linux con Wayland | No se muestran: Wayland no deja que ningún programa ponga una ventana sobre las demás |
| Android | Se muestran sobre las demás aplicaciones después de que el usuario remoto permite **Display over other apps**.<br>La aplicación tiene un botón para esto |

### Varios visores

Hasta 8 dispositivos que tienen el token pueden estar conectados al mismo tiempo, y cada dispositivo muestra la pantalla que eligió.
Todos los visores ven la pantalla, y un visor controla:

![Varios visores: todos ven la pantalla remota, y uno de ellos controla](../viewers.svg)

La barra muestra cuántos visores miran y quién controla. Un visor que entra controla de inmediato, y los demás miran. Un visor que
mira recupera el control con **Tomar el control**. El teclado, el mouse, **Ajustar**, el micrófono, el portapapeles y los archivos
llegan al equipo remoto solo desde el visor que controla. El equipo remoto imprime quién entra y quién se va.

### Varios equipos a la vez

Una página puede conectarse a varios equipos remotos al mismo tiempo, cada uno en su propia pestaña, y usted los dispone como quiera:

| Qué hace usted | Qué ocurre |
| --- | --- |
| **+** a la derecha de las pestañas | Vuelve el formulario. Pegue la cadena de otro equipo, y el equipo se abre en su propia pestaña junto a los demás.<br>**← Volver a los equipos conectados** vuelve sin conectar |
| Arrastra una pestaña a un borde de otro equipo | La pantalla se divide: los dos equipos lado a lado, o uno encima del otro.<br>Arrastre más pestañas, y ocuparán la página como un mosaico. Puede mover los bordes entre ellas |
| Arrastra una pestaña sobre las pestañas de otro grupo | La pestaña se une a ese grupo |
| **▣** | El grupo flota sobre los demás, en cualquier lugar de la página y con cualquier tamaño.<br>Pulse **▣** de nuevo para volver a poner el grupo entre los demás |
| **⧉** | El equipo se abre en su propia ventana del navegador. Ponga la ventana en otro monitor, o junto a otros programas.<br>Cuando cierra la ventana, el equipo vuelve como una pestaña.<br>Si el navegador bloquea la ventana, el navegador lo dice: permita las ventanas emergentes para la página |
| ✕ en una pestaña | Desconecta ese equipo |

Una pestaña muestra el nombre de su equipo, con ⟳ mientras se pierde la conexión y la página vuelve a conectar.

Solo los equipos que usted ve envían sus pantallas. Un equipo que está tras la pestaña de otro equipo, o bajo el formulario, no
captura ni codifica su pantalla, y su conexión no lleva video. El equipo sigue conectado y muestra su pantalla de inmediato cuando
usted pulsa su pestaña.

<a id="android"></a>
## Android

### Un teléfono como equipo remoto

La aplicación `AdHocRemoteDesk.apk` de la versión publicada es para un teléfono o una tableta con Android 10 o posterior. Muestra la
pantalla del teléfono en la misma página que usted usa para un equipo.

1. **En el teléfono**, instale `AdHocRemoteDesk.apk`. Android pide una vez que se permitan aplicaciones de este origen.
2. **En el teléfono**, abra AdHoc RemoteDesk y elija uno de los cuatro métodos, como en un equipo.
3. **En el teléfono**, pulse **Show this screen**.
4. **En el teléfono**, Android pregunta si debe mostrar la pantalla. Elija **the entire screen** (no una sola aplicación) y pulse
   **Start**. AdHoc RemoteDesk pide a Android toda la pantalla.
5. **En el teléfono**, envíe la cadena a la persona que se conecta. La aplicación pone de inmediato la cadena en el portapapeles
   del teléfono, marcada como sensible: Android 13 y posteriores no la muestran en la vista previa del portapapeles. Si no se copia
   nada más, la aplicación quita la cadena del portapapeles tras 60 segundos. **Share**, bajo la cadena, la envía a una aplicación de mensajería.

En el método ③ el teléfono está listo para usted de inmediato. En el método ④ espera la respuesta de la página: pegue la respuesta
en la aplicación. **Details** abre lo que dice la aplicación sobre cada paso.

Mientras el teléfono muestra su pantalla, una notificación lo indica. **Stop** en la notificación o en la aplicación detiene la
transmisión.

La aplicación conserva su token, como el programa, así que el token de la cadena no cambia de un inicio al siguiente. Para dejar
sin efecto las cadenas que entregó, pulse **🔑 New token: the lines given before let nobody in** bajo **Show this screen**. La aplicación
muestra la cadena nueva en el siguiente inicio.

Qué hace el teléfono en esta versión:

| Qué | Cómo |
| --- | --- |
| La pantalla | El hardware del teléfono la codifica, con el tamaño que acepta el codificador.<br>Cuando el teléfono gira, la imagen de la página también gira |
| El sonido | El sonido que reproducen las aplicaciones, si dejan que Android lo capture: música, video, juegos.<br>Las llamadas, nunca.<br>Para el sonido, Android pide el permiso del micrófono |
| Sus dedos y su mouse | Toques, deslizamientos, arrastres, una pulsación larga, dos dedos. El teléfono los recibe tal como usted los hace, no después.<br>El botón izquierdo del mouse es un dedo, el botón derecho es **Back**, el botón central es **Home**.<br>La rueda desplaza |
| Los botones del teléfono | **◁ ○ □** en la barra de la página: Atrás, Inicio, Aplicaciones recientes.<br>**Esc** también es Atrás |
| Su teclado | Lo que escribe va al campo con el foco en el teléfono, en cualquier idioma, porque la página envía caracteres, no teclas.<br>Desde Android 13, Enter, Backspace, Delete, las flechas, Home y End funcionan en el campo.<br>Antes de Android 13, solo funcionan Enter, Backspace y Delete (Enter desde Android 11) |
| Su micrófono | Pulse **Micrófono** en la página, y el teléfono reproduce su voz por su altavoz.<br>La aplicación deja fuera su propio sonido del sonido que envía, así que su voz no vuelve a usted |
| Texto e imágenes desde el equipo | **Ctrl+V** en la página los pega en el campo con el foco en el teléfono. Una imagen entra si la aplicación del teléfono acepta imágenes (una aplicación de mensajería lo hace).<br>Si el teléfono no permite controlarlo, están en el portapapeles del teléfono. Toque un campo, mantenga pulsado y toque **Paste** |
| Texto e imágenes hacia el equipo | **Ctrl+C** o **Ctrl+X** en la página copia en el teléfono, y la copia va de inmediato al portapapeles del equipo.<br>El usuario remoto también puede enviarlos:<br>• texto seleccionado en cualquier aplicación: **To the computer** en el menú de la selección<br>• texto o una imagen compartidos con AdHoc RemoteDesk, también desde la galería<br>• cualquier cosa copiada: **Send the clipboard** en la notificación<br>Después péguelos en el equipo |
| Archivos desde el equipo | Van a la carpeta de la aplicación: `Android/data/org.unirail.adhoc.remotedesk/files/Download` |
| Archivos desde el teléfono | Pulse **Obtener un archivo** en la página. El teléfono muestra su selector de archivos, el usuario remoto elige el archivo y la página lo guarda.<br>Solo el visor que controla puede pedirlo. El teléfono muestra como máximo 2 selectores a la vez, para todos los visores juntos |

Android deja que una aplicación lea el portapapeles solo mientras la aplicación está en primer plano. Por esta razón el teléfono no
envía su portapapeles por sí mismo: el texto va solo cuando alguien lo envía.

Para el control desde la página y para las marcas, el usuario remoto debe permitir dos permisos una sola vez (vea
[Qué permitir en el teléfono](#what-to-allow-on-the-phone)). Hasta entonces, el teléfono solo muestra su pantalla, y la barra de la página dice
**✋ El teléfono aún no permite controlarlo**. El mensaje desaparece en cuanto el usuario remoto activa el control.

Mientras AdHoc RemoteDesk muestra la pantalla, la pantalla del teléfono permanece encendida, porque Android detiene la transmisión
cuando el teléfono se bloquea. Si el teléfono se bloquea de todos modos, o alguien detiene la transmisión desde la barra del
sistema, el teléfono lo dice en una notificación. Entonces abra AdHoc RemoteDesk y muestre la pantalla de nuevo.

**Battery saving** es un ajuste de la aplicación: **Off**, **Auto** o **On**. El valor predeterminado es **Auto**. Cuando el ahorro
está activado, el teléfono envía una imagen más pequeña a 30 fotogramas por segundo como máximo, y una pantalla que no cambia se
vuelve a enviar después de 1,5 segundos, no después de 0,25 segundos. El costo es un poco más de retraso cuando la pantalla empieza a
cambiar. **Auto** activa el ahorro cuando la batería está al 20 % o menos, o cuando Battery Saver está activado, y lo desactiva
mientras el teléfono se carga. **On** mantiene el ahorro activado también mientras el teléfono se carga. Por debajo del 10 % y sin
carga, el teléfono envía 15 fotogramas por segundo como máximo. La aplicación muestra el estado, y el icono de la hoja en la barra de
la página se lo muestra al visor. Cuando la página está oculta, el teléfono detiene el codificador y la pantalla no lo alimenta.

<a id="what-to-allow-on-the-phone"></a>
### Qué permitir en el teléfono

La aplicación necesita estos permisos:

| Qué | Para qué | Cuándo |
| --- | --- | --- |
| Mostrar la pantalla | La imagen.<br>En la ventana de Android, elija **the entire screen** (no una sola aplicación) y luego **Start** | En cada inicio, porque Android lo pide cada vez |
| Micrófono, notificaciones | El sonido que reproducen las aplicaciones (Android lo concede como el permiso del micrófono).<br>La notificación de que se muestra la pantalla | Una vez, en el primer inicio |
| Display over other apps | Las marcas que dibuja el visor | Una vez. En la aplicación, **Allow** junto a **Marks over the screen** abre la página de Android. Active allí AdHoc RemoteDesk |
| Accesibilidad: **AdHoc RemoteDesk: control from the page** | Toques, deslizamientos, los botones del teléfono, escribir | Una vez, con los pasos siguientes |
| All files access | Las carpetas de todo el almacenamiento en el panel de archivos de la página. Solo cuando **Files in the page** está activado | Una vez. En la aplicación, **Allow** junto a **All files of the phone** abre la página de Android. Active allí AdHoc RemoteDesk |

La aplicación muestra lo que aún no está permitido bajo **Finish the setup, once**, y oculta esta sección cuando todo está permitido.
Algunos teléfonos, entre ellos los Xiaomi, desactivan el control cuando se instala una versión nueva de la aplicación. Entonces la
fila vuelve a aparecer: active el control como la primera vez.

La aplicación tiene dos interruptores para el panel de archivos de la página. Ambos están desactivados al principio.

| Interruptor | Qué puede hacer el visor cuando está activado |
| --- | --- |
| **Files in the page** | El visor que controla el teléfono ve sus carpetas, toma archivos de él y pone archivos en ellas (la opción `--allow browse`). Entonces la aplicación pide **All files access** |
| **Change files in the page** | El visor también puede cambiar el nombre, mover y copiar archivos y carpetas (la opción `--allow modify`). El interruptor solo funciona cuando **Files in the page** está activado. Cuando desactiva **Files in the page**, este interruptor también se desactiva |

La aplicación no puede eliminar en el teléfono, porque un teléfono no tiene una papelera que un programa pueda usar, y el programa solo elimina hacia una papelera. Cuando el visor pide eliminar un archivo, el teléfono lo conserva y la página dice que el archivo no pudo ir a la papelera.

Android deja que una aplicación controle otras aplicaciones solo como servicio de accesibilidad. Cada fabricante de teléfonos pone la
lista de estos servicios en un lugar distinto. Para activar el control, el usuario remoto hace estos pasos en el teléfono:

1. En AdHoc RemoteDesk, pulse **Turn on** junto a **Control from the page**. Android abre **Accessibility**.
2. Desplácese en **Accessibility** hasta el final, hasta la lista de servicios de las aplicaciones instaladas. En un teléfono Xiaomi,
   esta lista es **Downloaded apps** bajo **Permissions**:

   ![Los ajustes de Accessibility de un teléfono Xiaomi, con Downloaded apps al final](../android/accessibility.png)

3. Toque **AdHoc RemoteDesk: control from the page**. Active **Use AdHoc RemoteDesk: control from the page** y permítalo en la
   ventana que se abre. Entonces el interruptor está activado:

   ![El servicio de control de AdHoc RemoteDesk con su interruptor activado](../android/control-on.png)

   No necesita el interruptor de acceso directo que está debajo. Ese interruptor solo pone un botón de accesibilidad en la pantalla.

4. Si el interruptor está gris y Android dice que el ajuste está restringido, permita primero los ajustes restringidos para la
   aplicación. Android lo necesita para una aplicación instalada desde un archivo. Abra **Settings → Apps → AdHoc RemoteDesk**, toque **⋮**
   arriba a la derecha, toque **Allow restricted settings** y vuelva al paso 1.

Si la lista de servicios no está donde dice el paso 2, búsquela según el fabricante del teléfono:

<details>
<summary>Dónde pone cada fabricante la lista de servicios</summary>

| Teléfono | La lista de servicios en Accessibility |
| --- | --- |
| Xiaomi, Redmi, POCO (HyperOS, MIUI) | Pestaña **General**, al final: **Permissions → Downloaded apps** |
| Google Pixel, Motorola, Nokia: Android como lo hace Google | **Downloaded apps** (Android 12 y anteriores: **Installed services**) |
| Samsung (One UI) | **Installed apps** |
| OnePlus, OPPO, realme (OxygenOS, ColorOS) | **Downloaded apps** |
| vivo (OriginOS, Funtouch OS) | **Installed services** |
| Honor, Huawei (MagicOS, EMUI) | **Installed services** |

La ruta de Xiaomi es la ruta de HyperOS en Android 16. Los demás nombres son los que muestra cada sistema, y una versión nueva de un
sistema puede moverlos.

</details>

Si aun así no encuentra un ajuste, use la búsqueda de **Settings** (la lupa de arriba) con estas palabras:

| Para encontrar | Las palabras que buscar |
| --- | --- |
| El servicio en sí | AdHoc RemoteDesk |
| La lista de servicios | Downloaded apps, Installed services, Installed apps |
| El interruptor gris | Allow restricted settings |
| Las marcas | Display over other apps |

O pulse **How on this phone?** bajo la fila en la aplicación. El navegador del teléfono busca entonces en la web cómo hacerlo, con
el fabricante del teléfono y la versión de Android en las palabras de búsqueda.

<a id="a-phone-as-your-device"></a>
### Un teléfono como su dispositivo

La página funciona en Chrome en un teléfono o una tableta igual que en un equipo. Descargue `AdHocRemoteDesk.html` de la versión
publicada al teléfono, ábralo en Chrome y pegue la cadena del equipo remoto. Entonces sus dedos funcionan así:

| En su teléfono | En el equipo remoto |
|:--|:--|
| Tocar, arrastrar, una pulsación larga | Tacto en Windows y en Linux con Wayland.<br>El mouse en macOS y en Linux con X11 |
| Tocar, y de inmediato tocar y mantener en el mismo lugar | El botón derecho del mouse en ese lugar: el menú de lo que seleccionó el toque |
| Dos dedos que se mueven juntos | Cuando la vista está ampliada o en 1:1, mueven la vista en su teléfono.<br>Cuando se ve la pantalla completa, desplazan el contenido en el equipo remoto |
| Dos dedos que se separan o se juntan | Amplían la vista en su teléfono, no en el equipo remoto |
| Un dedo en un borde, cuando la vista está en 1:1 o ampliada | La vista se mueve en esa dirección |
| Tocar el campo, ⌨ en la barra y luego escribir | Aparece el teclado del teléfono y escribe el texto donde el equipo remoto tiene su cursor. ⌨ de nuevo oculta el teclado.<br>La pantalla remota sube con el teclado y mantiene su tamaño, así que el campo que tocó queda sobre el teclado.<br>Un toque en la pantalla no abre el teclado |
| ✏️ y luego un dedo | Dibuja sobre la pantalla del equipo remoto |
| ⌘ en la barra | Muestra bajo la barra una fila de las teclas que un teléfono no tiene: Ctrl, Alt, Shift, Win, Ctrl+Alt+Del, Esc, Tab, Del, las flechas, Home, End, PgUp, PgDn, F1-F12, PrtSc |

La barra se ajusta a la pantalla estrecha. Los archivos y la pantalla completa están en su menú ⋯. El asa de la barra oculta la
barra, y así la pantalla remota llena toda la pantalla del teléfono.

En la fila de teclas, Ctrl, Alt, Shift y Win permanecen pulsadas hasta la tecla siguiente. Toque **Ctrl** y luego **C** en el teclado
del teléfono, y el equipo remoto recibe Ctrl+C. Toque de nuevo una tecla mantenida para soltarla. La fila se desplaza hacia los
lados para las teclas posteriores a F1.

<a id="program-options"></a>
<a id="options-of-the-program"></a>

## Opciones del programa

Cuando inicia el programa sin opciones (con doble clic), pide en su ventana lo que necesita. Guarda sus respuestas en
`adhoc-remotedesk.settings` junto a él. Con opciones, el programa no pregunta nada, así que puede iniciarlo desde una consola, un
script o un servicio.

| Opción | Valor predeterminado | Qué hace |
|:--|:--|:--|
| `--listen <address:port>` | `0.0.0.0:8765` | Dónde espera el programa a la página en los métodos ① y ② |
| `--token <token>` | la variable `RDP_TOKEN`, si no el token de `adhoc-remotedesk.settings` | El token que debe dar la página.<br>Si `adhoc-remotedesk.settings` no tiene token, el programa crea uno y lo guarda allí |
| `--key <file>` | `host.key` junto al programa | La clave del equipo remoto. La página reconoce el equipo por esta clave |
| `--software` | | Windows: el procesador codifica el video, aunque la tarjeta gráfica pueda hacerlo. Entonces el video es H.264.<br>Una pantalla de más de 4096 píxeles de lado se envía entonces a la mitad de su tamaño |
| `--gdi` | | Windows: el programa copia la pantalla con GDI, no con la duplicación de DXGI, y el procesador codifica el video, como con `--software`. Lo hace por sí mismo cuando la duplicación no se inicia (una máquina virtual sin tarjeta gráfica, una sesión remota, un controlador que no la tiene).<br>GDI es más lento: una pantalla de 4K o más da menos fotogramas por segundo. La variable `RDP_GDI=1` hace lo mismo |
| `--relay <the line of the relay>` | puerto `40000` | Método ③: el programa se encuentra con la página a través de este retransmisor con AdHoc Relay.<br>Dé la cadena del retransmisor entre comillas, tal como la copia la página de AdHoc Relay en el router.<br>La forma de la cadena está debajo de la tabla |
| `--relay-password <16 characters>` | la variable `RDP_RELAY_PASSWORD` | La contraseña o clave del retransmisor, cuando la cadena de `--relay` no la tiene |
| `--forward <port>` o `--forward <address:port>` | | Solo con `--relay`.<br>El retransmisor lleva a este puerto del equipo remoto, como `3389` (Escritorio remoto de Windows), o a una dirección:puerto de su red. No lleva a AdHoc RemoteDesk.<br>Vea [El retransmisor para otros servidores](#relay) |
| `--direct` | | Método ④.<br>Primero el programa pide al router que abra el puerto `--listen` hacia este equipo, para una sola cadena.<br>Si el router no lo abre, el programa se encuentra con la página por WebRTC, y usted pega la cadena de la página en la ventana del programa.<br>Todo el tiempo, el programa también espera en `--listen` los métodos ① y ②.<br>No puede usarlo junto con `--relay` |
| `--deny <what>` | | Lo que los visores no pueden hacer, separado por comas: `input`, `clipboard`, `files`, `sound`, `microphone`, `privacy`, `restart`.<br>Por ejemplo, `--deny files,restart` |
| `--allow <what>` | | Lo que los visores pueden hacer solo cuando usted lo permite, separado por comas. Los nombres son `browse` y `modify`.<br>`browse`: un visor que controla el equipo puede listar sus discos y carpetas, crear una carpeta, tomar un archivo o una carpeta de él, y elegir la carpeta para los archivos que envía. Necesita `files`, así que `--deny files` lo impide.<br>`modify`: el visor también puede cambiar el nombre, mover, copiar y eliminar (hacia la papelera) lo que ve. Necesita `browse`.<br>El programa lo hace con los derechos del usuario de la consola.<br>Por ejemplo, `--allow browse,modify` |
| `--lang <code>` | el idioma que eligió en el menú, si no el idioma del sistema | El idioma de los textos del programa: `en`, `zh-CN`, `zh-TW`, `ja`, `ko`, `de`, `fr`, `es`, `pt` o `it`.<br>`--lang auto` toma el idioma del sistema, y no el que eligió en el menú.<br>El menú hace lo mismo con **6**, y guarda la elección. Las líneas de la actividad de archivos siguen en inglés |
| `--install`, `--uninstall` | | Windows, como administrador: crea el servicio que inicia el programa con Windows, o lo quita. El servicio toma los ajustes de `adhoc-remotedesk.settings` junto al programa. El menú hace lo mismo con **5** y luego **8** ([Iniciar con Windows](#start-with-windows)) |

La cadena de `--relay`:

- Antes del primer 👉 está la contraseña del retransmisor, o la clave de un puerto fijo o de un usuario.
- Después de `:` está el puerto de solicitudes del retransmisor, cuando no es 40000.
- Puede omitir el 👉 del final.
- Si la dirección del retransmisor cambia, la cadena tiene 🌐 en lugar del primer 👉, y el programa lee la dirección del retransmisor:
  - Cada parte entre dos 🌐 es una clave de lectura, 👉, el retransmisor donde el programa lee la dirección, `:` y el puerto de ese retransmisor.
  - Después del último 🌐 está el puerto de solicitudes del retransmisor por el que usted se conecta.
- Puede escribir 👉 como `>` y 🌐 como `@`.

Ejemplos:

```text
adhoc-remotedesk --token MySecretToken2026          a token of your own, not the kept one
adhoc-remotedesk --listen 192.168.1.20:9000         only in the local network, on port 9000
adhoc-remotedesk --relay 'Tr7kQ2xZp4Lm9sWd👉router.example.org:20000👉'                      a relay whose port of requests is 20000
adhoc-remotedesk --relay 'Fx2pL8wNq7Rk3mZa👉router.example.org:40000👉'                      the key of a fixed port of it: the same line at every start
adhoc-remotedesk --relay 'Tr7kQ2xZp4Lm9sWd🌐Rk8mP2qLx3Vb7NtY👉198.51.100.9:40000🌐40000👉'  its address changes: read at 198.51.100.9
```

<a id="safety"></a>
## Seguridad

**El token**

- Solo entra quien tiene el token.
- Después de 5 tokens incorrectos seguidos desde una dirección, el equipo remoto no deja entrar a esa dirección durante un minuto. Un token correcto borra la cuenta
  de su dirección. La cuenta de una dirección empieza de nuevo tras 10 minutos sin un token incorrecto. Una dirección IPv6 cuenta por sus primeros 64 bits (su red /64),
  porque un equipo puede usar cualquier dirección de esa red.
- Las páginas que encuentran el programa por WebRTC (método ④ con dos cadenas, y método ③ después de que la sesión pasa a la vía directa) vienen de la propia
  dirección del programa, así que comparten una sola cuenta. El límite de conexiones de una dirección no se aplica a ellas.
- Mientras los tokens incorrectos del último minuto, de todas las direcciones juntas, sean 200 o más, el equipo remoto no deja entrar a nadie.
- El programa acepta como máximo 64 conexiones a la vez, 16 de ellas desde una dirección, y 40 conexiones nuevas desde una dirección en 10 segundos. Cierra una
  conexión que no ha iniciado sesión después de 45 segundos.
- El programa crea el token en su primer inicio y lo conserva, así que la cadena no cambia. `--token` da otro token.
- `adhoc-remotedesk.settings`, junto al programa, guarda el token como texto sin cifrar. En Linux y macOS, el programa crea este archivo, y el archivo de la clave,
  solo para su propietario. Con el servicio en Windows, solo el sistema y los administradores pueden leerlos. En los demás casos, cualquiera que pueda leer la carpeta
  del programa puede leer el token.
- Para dejar sin efecto todas las cadenas entregadas antes, pulse **5** y luego **9** ([Token nuevo](#new-token)).
- Las cadenas con el token pasan por el portapapeles. Un historial del portapapeles (en Windows, **Win+V**) o un portapapeles
  compartido entre dispositivos las conserva. La aplicación del teléfono marca la cadena como sensible y la quita tras 60 segundos.
- La página guarda [sus equipos](#your-computers) en su navegador, con sus cadenas y tokens. Cualquiera que use ese navegador puede
  conectarse a ellos mientras el programa de allí se ejecuta con el mismo token.
- ✕ junto a un equipo de la lista hace que la página lo olvide.

**La clave**

- La página comprueba la clave del equipo remoto.
- Si responde una clave distinta en una dirección que la página conoce, la página la rechaza, porque puede que responda allí otro
  equipo.

**Cifrado**

- Todo lo que hay entre su dispositivo y el equipo remoto está cifrado con [Noise](https://noiseprotocol.org/).
- Los routers del camino y el retransmisor pasan los datos sin leerlos.

**El retransmisor**

- `adhoc-remotedesk.settings`, junto al programa, guarda la contraseña del retransmisor como texto sin cifrar, aparte de la
  dirección del retransmisor.
- Ese archivo tiene la protección que se dijo arriba para el token: cualquiera que pueda leerlo puede leer esa contraseña.
- La contraseña o la clave del retransmisor nunca viaja por la red. El programa nombra la contraseña o la clave por su id y firma
  con ella.
- El programa acepta solo las respuestas que firmó la clave.
- El retransmisor da el puerto de encuentro solo al id del programa: 8 bytes aleatorios, nuevos en cada inicio.
- El retransmisor da un puerto fijo solo a su clave.
- Solo la dirección desde la que el programa envió su solicitud puede abrir el puerto de encuentro.
- Quien llegue al puerto de encuentro sigue necesitando el token.
- Con `--forward`, el retransmisor lleva directamente al servidor indicado. Quien llame al puerto de encuentro llega a ese
  servidor, sin token de AdHoc RemoteDesk.
- El inicio de sesión propio de ese servidor es entonces su única protección. Vea [El retransmisor para otros servidores](#relay).

> [!WARNING]
> Dé al servidor que está tras `--forward` un inicio de sesión difícil de adivinar, porque habrá quien intente adivinarlo. Para
> Escritorio remoto de Windows, use una contraseña larga y propia, de 16 caracteres o más.

**Método ④**

- Con una cadena, el router abre el puerto del programa a internet mientras el programa se ejecuta, como en el método ②.
- Entonces solo entra quien tiene el token, y el puerto se cierra cuando el programa se detiene.
- Con dos cadenas, la respuesta del programa lleva el token, y la respuesta va solo a la persona que envió la cadena.
- Los servidores STUN conocen las direcciones de ambos lados y nada más.
- Los datos van directamente entre ambos lados, cifrados dos veces: por DTLS, y por Noise dentro de él.

**El teléfono**

- La aplicación controla el teléfono solo mientras muestra su pantalla, y solo para el visor que tiene el token.
- El servicio de accesibilidad de la aplicación no hace nada más.
- El usuario remoto puede desactivar el servicio en los ajustes del teléfono en cualquier momento.
- La aplicación pone la cadena, que contiene el token, en el portapapeles marcada como sensible, y la quita tras 60 segundos si sigue allí.
- Solo la propia aplicación puede hacer que el teléfono envíe su portapapeles al equipo. Ninguna otra aplicación puede.
- La aplicación deja fuera su propio sonido del sonido que envía, así que el micrófono de la página no vuelve a la página.

**Lo que decide el usuario remoto**

- El usuario remoto elige lo que pueden hacer los visores ([Ajustes del programa](#settings-of-the-program)). El programa rechaza lo
  que está desactivado, sea lo que sea lo que pida una página.
- La privacidad se desactiva sola cuando el visor que la activó se va, o deja de controlar.
- El panel de archivos está desactivado hasta que el usuario remoto lo permite (`--allow browse`, o **0** en los ajustes). Entonces
  un visor que controla el equipo puede leer y escribir donde pueda el usuario de la consola, y en ningún otro sitio. Con el
  servicio, el programa actúa como el usuario que tiene la sesión iniciada en la consola. Si no hay nadie con la sesión iniciada,
  el panel rechaza.
- El panel muestra un vínculo (un vínculo simbólico, una unión o cualquier otro punto de reanálisis) y nunca entra en él. El programa
  rechaza una ruta que pasa por un vínculo.
- Cambiar archivos está desactivado hasta que el usuario remoto también lo permite (`--allow modify`, o **m** en los ajustes). El
  programa no sobrescribe un archivo: un nombre que ya existe hace que ese elemento falle. No modifica la raíz de un disco, las
  carpetas del sistema, la carpeta del programa ni sus archivos de clave y de ajustes. Eliminar mueve el elemento a la papelera y
  nunca lo elimina definitivamente. Cuando la papelera no puede aceptar el elemento, el elemento se queda.
- El programa escribe cada uso del panel en su ventana como una línea con la hora: quién listó qué, quién tomó qué, quién eligió una
  carpeta, quién cambió qué, y cada rechazo ([File activity](#file-activity)).

**El servicio de Windows**

- El servicio ejecuta el programa como el sistema, así que el visor llega a la pantalla de inicio de sesión y a los avisos de
  Windows (UAC). Quien tiene la cadena y su token entra en cualquier momento, sin nadie en el equipo remoto. Mantenga la cadena en
  privado.
- El servicio guarda una copia de `adhoc-remotedesk.settings` en su carpeta. Para cambiar el token, pulse **5**, luego **9**, y
  desactive el servicio y actívelo de nuevo con **8**. Entonces el usuario remoto le envía la cadena nueva.
- El servicio guarda `host.key`, `adhoc-remotedesk.settings` y el archivo de la cadena en su carpeta solo para el sistema y los administradores. Los demás usuarios
  del equipo no pueden leerlos.
- **Pedir permisos de admin.** inicia el programa de nuevo como administrador. El programa entrega el token y la contraseña del retransmisor al proceso nuevo en un
  archivo temporal, que el proceso nuevo lee y borra, y no en la línea de comandos, que otros programas del equipo pueden leer.
- **Ctrl+Alt+Del** usa la biblioteca `sas.dll` de Windows. El programa la carga solo desde la carpeta `System32`.
- El servicio no muestra ninguna ventana: el usuario remoto no ve noticias de quién se conecta ni ninguna línea de la actividad de
  archivos. Su registro es `adhoc-remotedesk-service.log`, en `C:\Program Files\AdHoc RemoteDesk`.
- Los archivos pegados desde la página van a `C:\ProgramData\AdHoc RemoteDesk\pasted`, donde pueden leerlos todos los usuarios del
  equipo. El programa conserva allí los dos últimos pegados y elimina los más antiguos.

<a id="when-something-goes-wrong"></a>
## Cuando algo falla

Si el programa se bloquea en Windows, su ventana muestra qué falló y permanece abierta hasta que usted pulsa **Enter**. El programa
también escribe el informe en `adhoc-remotedesk-crash.log`, junto al programa, o en `%TEMP%` si no puede escribir junto a sí mismo.
El informe muestra:

- qué falló,
- la biblioteca donde falló,
- las llamadas que llevaron hasta allí.

Si esa biblioteca no está en la carpeta del programa, pertenece a Windows o a otro programa, como una VPN o un antivirus. Si no
pertenece a Windows, desactive ese otro programa e inicie AdHoc RemoteDesk de nuevo. Si la ventana dice que la biblioteca es un
proveedor por capas de Winsock (un LSP), desactivar el otro programa no ayuda. Siga los pasos que indica la ventana. Cuando informe
de un bloqueo, adjunte el archivo de registro.

Las tablas siguientes enumeran lo que puede ver en la página, en la ventana del programa y en un teléfono. La página muestra sus
mensajes bajo la imagen, junto a sus partes o en su barra.

**Cualquier método**

| La página dice | Por qué | Qué hacer |
|:--|:--|:--|
| `El equipo no responde` | La dirección no llega al equipo remoto, o el programa no se ejecuta allí | Compruebe la dirección y el puerto.<br>Desde otra red, use el método ②, ③ o ④ |
| `Rechazado: token incorrecto.` | El token no coincide | Copie de nuevo el token.<br>Para el método ③, copie de nuevo la cadena completa |
| `Rechazado: demasiados tokens incorrectos` | 5 tokens incorrectos seguidos desde su dirección, o muchísimos tokens incorrectos de todas las direcciones | Espere un minuto |
| `Rechazado: el equipo ya tiene el máximo de visores permitido.` | Ya hay 8 visores conectados | Espere hasta que se vaya un visor |
| `El equipo responde con otra clave` | El equipo remoto tiene un archivo de clave nuevo, o responde otro equipo en esa dirección | Si la clave cambió a propósito, pulse **Olvidar la clave de este equipo** |
| `Esa no es una cadena de un equipo remoto: …` | Pegó otra cosa en el campo de la flecha | Pegue la cadena completa que imprimió el programa, por ejemplo `192.168.1.20:8765/K7QM2XHP9RTA4WZD8CNE-24NDRCK9` |
| `Falta el token: …` | El campo tiene solo la dirección, sin `/` ni el token | Pegue la cadena completa que imprimió el programa |

**Método ③**

| Lo que ve | Por qué | Qué hacer |
|:--|:--|:--|
| La página no entra, y el programa espera | La cadena es de un inicio anterior del programa.<br>O el equipo remoto estuvo suspendido un minuto o más, y el retransmisor ya no conserva su puerto | El usuario remoto inicia el programa de nuevo y envía la cadena nueva.<br>El usuario remoto desactiva la suspensión |
| El programa dice `AdHoc Relay: no port of meeting from …` | Una contraseña o clave incorrecta.<br>O un puerto de solicitudes incorrecto (una cadena de puerto fijo con su propio puerto).<br>O el retransmisor bloquea la dirección del equipo remoto tras claves incorrectas | Copie de nuevo la cadena del retransmisor desde la página de AdHoc Relay en el router, porque su contraseña o su puerto pueden cambiar.<br>Vea [AdHoc Relay](https://github.com/AdHoc-Protocol/AdHocRelay#when-something-goes-wrong) |
| Varias reconexiones rápidas y después no hay conexión | AdHoc Relay bloquea una dirección durante 10 minutos tras 5 conexiones de menos de 20 segundos desde la misma dirección y el mismo puerto. Varias reconexiones rápidas seguidas pueden alcanzar este límite | Espere 10 minutos.<br>O use otra vía |

**Método ④, en la página**

| La página dice | Por qué | Qué hacer |
|:--|:--|:--|
| `Conexión directa: este dispositivo y el equipo remoto no se conectarán directamente` | La red de su dispositivo le da un puerto nuevo para cada dirección, como hacen las redes móviles. El router del equipo remoto solo deja pasar lo que solicitó.<br>La página lo detecta cuando crea su cadena, y el programa lo detecta en su inicio, antes del encuentro | Use el método ③.<br>O conecte su dispositivo a Wi-Fi.<br>O redirija un puerto al equipo remoto en su router |
| `Conexión directa: el equipo remoto no respondió a ninguna comprobación` | El router del equipo remoto, o un firewall en el equipo remoto, no deja pasar nada que el equipo remoto no haya solicitado.<br>Encima de este mensaje, el registro muestra cada dirección del equipo remoto, las comprobaciones enviadas allí y las comprobaciones respondidas | Use el método ③.<br>O redirija un puerto al equipo remoto en su router |
| `Conexión directa: llegaron las comprobaciones del equipo remoto, pero ninguna de sus respuestas` | Algo entre su dispositivo y el equipo remoto deja pasar el tráfico en una sola dirección | Use el método ③ |
| `Conexión directa: las direcciones se encontraron, pero el canal cifrado no se abrió` | El programa abandonó este encuentro porque lo detuvieron, pasaron 15 minutos, o la respuesta corresponde a una cadena anterior | Pulse **Crear la cadena** y envíe la cadena nueva |
| `Esta respuesta corresponde a una cadena anterior: …` | Llegó una respuesta (`rd1a.…`), pero esta página no creó una cadena, porque alguien recargó la página después de que creó la cadena | Pulse **Crear la cadena** y envíe la cadena nueva |
| `Se perdió la conexión directa: cree una nueva.` | Se interrumpió la conexión del método ④ | Pulse **Crear la cadena** y envíe la cadena nueva |
| La línea de estadísticas de la página termina con `puntero y sonido: flujo` | El canal de datagramas no está abierto. El navegador no admite canales de datos WebRTC, o la página y el programa no son de la misma versión | Use un navegador que admita canales de datos WebRTC.<br>Use la página que entrega el programa.<br>No se pierde nada: la sesión funciona por el flujo |

**Método ④, en la ventana del programa**

| Lo que ve | Por qué | Qué hacer |
|:--|:--|:--|
| El programa dice `Not a line of the page` | Se pegó otra cosa en la ventana del programa | Pegue la cadena completa de la página, `rd1o.…` |
| El programa dice `None of the 11 public STUN servers answers` en su inicio, o `No public STUN server answered` en un encuentro | El equipo remoto no llega a ningún servidor STUN. No tiene internet, o un firewall bloquea UDP | Entonces solo una página de la misma red puede encontrarse con el equipo remoto.<br>Use el método ① o ③ |
| El programa no muestra ninguna cadena propia y pide de inmediato la cadena de la página | El router no habla UPnP, NAT-PMP ni PCP, o los tiene desactivados.<br>O el router está tras el NAT del proveedor (CGNAT) o tras otro router | Use [dos cadenas](#way-4-two).<br>O active UPnP en los ajustes del router.<br>O use el método ③ |
| El programa dice `The router gave another port` | El router se reinició y dio un puerto nuevo | Envíe la cadena nueva que muestra el programa |
| La cadena de internet no conecta desde la misma red | El router no devuelve a la red las conexiones dirigidas a su propia dirección | En esa red, pulse **1** en la página.<br>Pegue la cadena de internet con la dirección del equipo remoto en esa red y el puerto 8765: vea [Una cadena](#way-4-one) |
| El programa dice `The router of this computer is strict` en su inicio | El NAT del router da un puerto distinto para cada servidor | Una página en una casa o en una oficina se encuentra con el equipo remoto.<br>Un teléfono en una red móvil necesita el método ③ |
| El programa dice `The router of this computer lets in only what it asked for` en su inicio | El router descarta el tráfico de una dirección y un puerto a los que el equipo remoto no envió nada. Los servidores STUN respondieron desde otra de sus direcciones, como pidió el programa, y no llegó nada | Lo mismo que en la fila anterior.<br>Una página en una casa o en una oficina se encuentra con el equipo remoto.<br>Un teléfono en una red móvil necesita el método ③ |
| El programa dice `This page will not meet this computer directly` | El router es como en las dos filas anteriores, y la red de la página le da un puerto nuevo para cada dirección | Use el método ③, o la página en Wi-Fi |

**La página**

| Lo que ve | Por qué | Qué hacer |
|:--|:--|:--|
| La página abierta desde un sitio `https://` no se conecta | Una página así solo puede conectarse a `wss://`, pero el programa habla `ws://` (cifra por sí mismo) | Abra la página desde el disco o desde un sitio `http://` |
| El inicio de sesión falla y la página dice que la conexión está cerrada | La página y el programa son de versiones distintas, y no funcionan juntos | Use la página que da el programa, porque el programa sirve su propia página.<br>Una copia guardada del archivo de la página debe ser de la misma versión que el programa |
| Pocos fotogramas por segundo en una pantalla grande | La tarjeta gráfica del equipo remoto no tiene codificador de video | Active **Ajustar** y reduzca su ventana |

**Un teléfono**

| Lo que ve | Por qué | Qué hacer |
|:--|:--|:--|
| `✋ El teléfono aún no permite controlarlo` | El control está desactivado en los ajustes de accesibilidad del teléfono.<br>Algunos teléfonos, entre ellos los Xiaomi, lo desactivan cuando se instala una versión nueva de la aplicación | El usuario remoto lo activa, vea [Qué permitir en el teléfono](#what-to-allow-on-the-phone) |
| El interruptor del control está gris | Android restringe una aplicación instalada desde un archivo | **Settings → Apps → AdHoc RemoteDesk → ⋮ → Allow restricted settings**, y luego active el interruptor |
| La página ya no muestra la pantalla del teléfono | El teléfono se bloqueó, o alguien detuvo la transmisión desde la barra del sistema. La notificación de la aplicación lo dice | Abra AdHoc RemoteDesk en el teléfono y pulse **Show this screen** de nuevo |
| Las marcas no se muestran | **Display over other apps** está desactivado para AdHoc RemoteDesk | En la aplicación, pulse **Allow** junto a **Marks over the screen** |
| Una imagen pegada no aparece | La aplicación en primer plano no acepta imágenes en ese campo | Pegue la imagen en una aplicación que acepte imágenes, por ejemplo una de mensajería o de notas |
| La pantalla de una aplicación se ve negra en la página | La aplicación oculta su pantalla de la captura, por ejemplo una aplicación de banco, de pagos o de contraseñas | Nada ayuda, porque Android no deja que ningún programa vea esa pantalla |

<a id="limits"></a>
## Límites

**Equipos**

- Sin el servicio, el programa no puede llegar a la pantalla de inicio de sesión, a Ctrl+Alt+Del ni a las confirmaciones de Windows
  (UAC), porque se ejecuta en la sesión del usuario remoto. Con el servicio ([Iniciar con Windows](#start-with-windows)) sí puede.
- El servicio es solo de Windows. En Linux y macOS, el programa no se inicia solo con el sistema.
- La privacidad es solo de Windows 10, versión 2004, y posteriores.
- El programa impide por sí mismo que el equipo se suspenda mientras se ejecuta. Una suspensión pedida a mano, o una tapa cerrada,
  no puede impedirlas: un equipo suspendido no deja entrar a nadie, pero Wake-on-LAN puede activarlo.
- En Linux, la tarjeta gráfica codifica el video cuando su controlador ofrece VA-API. Sin VA-API, lo codifica el procesador, así que
  una pantalla grande da menos fotogramas por segundo. Windows hace lo mismo cuando la tarjeta gráfica no tiene codificador de video.
- En Windows, el programa desactiva el modo QuickEdit de su consola mientras se ejecuta, y lo vuelve a activar cuando el programa termina. Así, un clic o una
  selección con el mouse en la ventana no detiene el programa.
- En Linux con Wayland, **Ajustar** no hace nada y las marcas no se muestran.
- En Linux con X11 y en macOS, el tacto funciona como el mouse.
- Su micrófono se reproduce por los altavoces del equipo remoto, así que los programas del equipo remoto no lo oyen como micrófono.
- En Linux, una imagen copiada en el equipo remoto llega a la página en menos de un segundo, porque el programa comprueba el
  portapapeles a intervalos.

**El panel de archivos: cambios**

- Una solicitud cambia como máximo 256 elementos. Un visor tiene un cambio a la vez, y un cambio que dura más de 10 minutos se
  detiene.
- Un cambio nunca sobrescribe. Un movimiento o una copia a una carpeta donde ya existe el nombre falla para ese elemento.
- Una carpeta no puede ir dentro de sí misma. Un vínculo, una unión y cualquier otro punto de reanálisis no se siguen: una copia de
  una carpeta que tiene uno dentro falla, y el programa elimina lo que había copiado.
- Un movimiento de un disco a otro es una copia, una comprobación de la cantidad y de los bytes, y luego la eliminación del origen
  hacia la papelera. Cuando la papelera lo rechaza, el programa elimina la copia y el origen se queda.
- En Windows, Eliminar usa la papelera de reciclaje del disco del elemento. El elemento debe estar en un disco fijo, su ruta debe
  tener menos de 259 caracteres (las otras acciones del panel aceptan rutas de hasta 4096 caracteres, vea más abajo), la papelera
  debe estar activada y el elemento debe caber en ella. Después de la llamada, el
  programa comprueba que el elemento ya no está y que la papelera tiene un registro de él. Cuando falla una comprobación, la
  respuesta es un fallo, y el programa nunca elimina definitivamente. La comprobación puede no funcionar cuando el programa se
  ejecuta como servicio de Windows, porque el shell de Windows no admite servicios.
- En Linux, macOS y Android, un movimiento que no debe sobrescribir comprueba primero el nombre y luego mueve, así que un archivo
  creado en ese instante por otro programa puede quedar sobrescrito.
- Un teléfono no tiene papelera, así que Eliminar no funciona en él.

**Teléfonos**

- El teléfono necesita Android 10 o posterior. Android pide permiso para mostrar la pantalla en cada inicio, y detiene la
  transmisión cuando el teléfono se bloquea.
- La pantalla de bloqueo y las pantallas del sistema que se ocultan a la accesibilidad no reciben entrada. Las aplicaciones que
  ocultan su pantalla se ven en negro.
- Un teléfono no tiene un puntero que pase por encima, así que el mouse se mueve solo mientras su botón está pulsado. El teclado
  escribe texto, no teclas.
- Los archivos no van por el portapapeles de un teléfono que es el equipo remoto: Android no tiene allí una lista de archivos. Use
  los botones de archivos.

**En todas partes**

- El sonido ocupa unos 128 kbit/s mientras suena algo, el micrófono unos 32 kbit/s. El silencio no se envía.
- El portapapeles lleva texto, imágenes (PNG, hasta 16 MB) y archivos.
- Wake-on-LAN necesita otro equipo de la misma red con el programa en ejecución, y Wake-on-LAN activado en la tarjeta de red del
  equipo que se va a activar.
- La carpeta de recepción y **Guardar aquí** con una carpeta funcionan solo en Chrome y Edge en un equipo. En otros casos los
  archivos llegan como descargas, uno por uno.
- La etiqueta junto al puntero, y el soltar sobre una carpeta que está bajo él, necesitan un equipo remoto con Windows.

**El panel de archivos: listas, nombres y transferencias**

- Cada respuesta de un listado tiene 500 entradas como máximo, y menos cuando los nombres son largos: los nombres de una respuesta ocupan unos 128 KiB como máximo.
  El visor pide la parte siguiente hasta que la respuesta dice que no hay más.
- Una carpeta de más de 50 000 entradas no se lista. Un listado que tarda más de 5 segundos se detiene.
- Un visor puede tener 4 solicitudes de listado en el panel a la vez, y todos los visores juntos 32. El programa responde a las demás con una respuesta de ocupado,
  y el panel dice **El equipo está ocupado. Inténtelo de nuevo en un momento.**
- Una ruta tiene como máximo 4096 caracteres y como máximo 64 partes. Un nombre tiene como máximo 255 caracteres. Una ruta tiene
  `/` entre las partes. En Windows empieza con una letra de unidad, como `C:/`. Un nombre con `<>:"|?*`, un nombre que termina con
  un punto o un espacio y un nombre de dispositivo (como `CON` o `NUL`) no son nombres de archivo para el panel.
- Un nombre con un carácter de control o una marca de dirección, y un nombre de más de 255 caracteres, se muestra con la marca � en
  lugar de cada uno de esos caracteres. El panel no puede abrir ese archivo o carpeta.
- Una carpeta tomada del panel, y los archivos de un pegado desde el equipo remoto, tienen como máximo 100 000 archivos, y ningún límite de bytes: el disco de su
  dispositivo dice cuándo está lleno. Una carpeta de más archivos se rechaza, y un pegado de más archivos envía los primeros 100 000. El panel no toma un disco
  entero. Un grupo de archivos va en una transferencia, y una segunda transferencia no puede empezar hasta que termine la primera.
- Una carpeta nueva se crea con un nombre libre. Si el nombre está ocupado, el panel lo dice y no crea nada.
- El panel empieza con los discos y los accesos directos (Desktop, Downloads, Documents, Pictures) del usuario de la consola.

**Los métodos**

- El método ② rara vez funciona con datos móviles, porque el operador no da al teléfono una dirección pública.
- El método ③ funciona solo con IPv4, como AdHoc Relay. El equipo remoto no debe suspenderse (vea [Por AdHoc Relay](#way-3)). Con un
  puerto dinámico, la cadena cambia en cada inicio del programa: solo un puerto fijo la conserva tras un reinicio.
- El método ④ con una cadena funciona solo con IPv4 y TCP, en el puerto de `--listen`. Si el programa lo pide al router por UPnP, el
  router puede dar un puerto distinto hacia fuera, y la cadena muestra ese puerto.
- El método ④ con dos cadenas necesita un par de cadenas nuevo para cada visor y después de cada interrupción. No tiene retransmisor
  (TURN), así que estos casos necesitan el método ③:
  - dos NAT simétricos,
  - un teléfono en una red móvil y un router que solo deja pasar lo que solicitó.

<a id="building"></a>
## Compilación

GitHub compila todo. Cada ejecución de [`build.yml`](../../.github/workflows/build.yml) genera:

- el programa para Windows, Linux y macOS, cada uno con su biblioteca de cifrado junto a él,
- el instalador de cada programa de Windows, y el paquete `.deb` para Debian y Ubuntu,
- `THIRD_PARTY_NOTICES.md` y `SHA256SUMS.txt`, el SHA-256 de cada archivo de la versión publicada,
- la aplicación Android (`android/`), con el programa como su biblioteca, para las ABI arm64-v8a, armeabi-v7a y x86_64,
- la página.

Cuando un push a `main` supera todas las compilaciones, el flujo de trabajo publica los resultados como la versión publicada de la
versión indicada en `host/Cargo.toml` (`v1.0.0`). Una versión nueva recibe su propia publicación. Cuando se vuelve a compilar la misma
versión, los archivos nuevos reemplazan los archivos de su publicación.

Para compilar localmente:

```text
cd host
cargo build --release --locked     the program: host/target/release/adhoc-remotedesk

cd viewer
npm ci
npm run build                      the page: viewer/AdHocRemoteDesk.html, one file; viewer.html with viewer.js beside it
npm run pictures                   the pictures of this README: docs/*.svg
```

`--locked` y `npm ci` compilan con las versiones de `host/Cargo.lock` y `viewer/package-lock.json`, y fallan cuando un archivo de bloqueo no concuerda con su
manifiesto. Para tomar versiones más nuevas, ejecute `cargo update` en `host` o `npm update` en `viewer`. Luego ejecute `node packaging/notices.mjs` desde la raíz
del repositorio, para volver a hacer `THIRD_PARTY_NOTICES.md` y `third-party/`.

La compilación del programa también pone la biblioteca de cifrado junto al programa. Toma el archivo de la versión publicada en la que confía `host/adhoc-crypto.lock`,
y comprueba el SHA-256 del archivo. Si el hash no es el que figura en la lista, la compilación se detiene y borra el archivo. Para confiar en una versión más nueva de
adhoc-crypto, compruebe su commit y sus archivos, ponga sus hashes y su commit en `host/adhoc-crypto.lock` (el encabezado de ese archivo dice cómo) y pruebe la
compilación en cada sistema. Tres variables de entorno cambian esto:

| Variable | Qué hace |
|:--|:--|
| `ADHOC_CRYPTO=off` | La compilación no descarga ninguna biblioteca: ponga su propia biblioteca junto al programa |
| `ADHOC_CRYPTO_URL` | La compilación descarga la biblioteca de esta dirección, por ejemplo su propia compilación. No comprueba el archivo, salvo que `ADHOC_CRYPTO_SHA256` dé el hash |
| `ADHOC_CRYPTO_SHA256` | El hash de 64 dígitos hexadecimales que debe tener el archivo, en lugar del hash de `host/adhoc-crypto.lock` |

En Linux, instale estas bibliotecas antes de compilar el programa:

```text
sudo apt-get install pkg-config clang libclang-dev libpipewire-0.3-dev libspa-0.2-dev libpulse-dev nasm
```

<details>
<summary>La aplicación Android y su firma</summary>

Para compilar la aplicación Android, necesita el [Android NDK](https://developer.android.com/ndk) y
[cargo-ndk](https://github.com/bbqsrc/cargo-ndk). La biblioteca de cifrado proviene de su propia versión publicada y va junto al
programa, con el nombre que carga la aplicación. El script `packaging/adhoc-crypto.sh` toma el archivo de la versión en la que confía `host/adhoc-crypto.lock` y comprueba su SHA-256:

```text
cd host
cargo ndk -t arm64-v8a --platform 29 rustc --lib --release --crate-type cdylib
cp target/aarch64-linux-android/release/libadhoc_remotedesk.so ../android/src/main/jniLibs/arm64-v8a/
sh ../packaging/adhoc-crypto.sh fetch adhoc-crypto-android-arm64.so ../android/src/main/jniLibs/arm64-v8a/libadhoc-crypto-0.1.so

cd android
gradle assembleRelease             the app: android/build/outputs/apk/release/
```

El flujo de trabajo firma el APK de la versión publicada con la clave de los secretos del repositorio: `ANDROID_KEYSTORE`,
`ANDROID_KEYSTORE_PASSWORD` y `ANDROID_KEY_ALIAS`. Como resultado, una versión nueva se instala sobre la anterior. Sin estos
secretos, una clave de depuración firma el APK.

</details>

Después de cambiar la tabla de teclas (`keymap/dom_code_data.inc`), ejecute `node keymap/gen.mjs`.

<details>
<summary>Las carpetas y los archivos</summary>

- [`RemoteDesk.cs`](../../RemoteDesk.cs): la descripción del protocolo que usan el programa y la página.
- [`host/`](../../host): el programa, en Rust.
  - `src/relay.rs`: método ③, la cadena del retransmisor, y lo que hace el programa con una conexión después del encuentro. El
    encuentro en sí está en el entorno de ejecución de AdHoc, en `protocol/lib/network/TCP/relay.rs`.
  - `src/portmap.rs`: método ④, el puerto del router, por UPnP, NAT-PMP y PCP.
  - `src/direct.rs`: método ④, WebRTC con [str0m](https://github.com/algesten/str0m).
- [`viewer/`](../../viewer): la página, en TypeScript.
  - `src/direct.ts`: método ④.
  - `src/scene.ts`: la imagen de la página, en un estilo dibujado a mano hecho con [Rough.js](https://roughjs.com), con texto en la
    fuente [Coming Soon](https://fonts.google.com/specimen/Coming+Soon).
- [`android/`](../../android): la aplicación del teléfono, en Kotlin. Captura la pantalla y el sonido con MediaProjection, controla
  el teléfono mediante su servicio de accesibilidad (`ControlService.kt`) y dibuja las marcas sobre otras aplicaciones. El programa
  es la biblioteca de la aplicación, `libadhoc_remotedesk.so`, compilada desde `host/` (`src/android/`).
- [`keymap/`](../../keymap): la tabla de teclas del teclado.
- [`docs/`](../../docs): las imágenes de este README. `npm run pictures` las dibuja a partir del propio código de la página, así que
  muestran la página tal como es y se mueven solas, como lo hace la página.

</details>

<a id="generate"></a>

<details>
<summary>Generar de nuevo el código del protocolo</summary>

Después de cambiar `RemoteDesk.cs`, genere de nuevo el código del protocolo con AdHocAgent:

```text
AdHocAgent RemoteDesk.cs generated
```

AdHocAgent coloca el código en `host/protocol` y `viewer/protocol` según las rutas de `generated/RemoteDesk.md`. En una copia nueva
del repositorio, ese archivo aún no tiene rutas. Para añadirlas:

1. Al final de la línea `Machine`, añada `[](/<folder of the repository>/host/protocol/)`.
2. Al final de la línea `Viewer`, añada `[](/<folder of the repository>/viewer/protocol/)`.
3. En el mismo archivo, active el paso de rustfmt: cambie su `regexp-off` por `regexp`.
4. Ejecute AdHocAgent sobre `RemoteDesk.md`.

La carpeta `generated/` queda fuera del repositorio, porque sus rutas pertenecen a un solo equipo.

</details>

<details>
<summary>Video, sonido y el Web Worker</summary>

El video y el sonido usan código escrito a mano, no los paquetes generados, para que un fotograma o un paquete no reserve memoria:

- `Machine.VideoPacket` en ambos lados: `Frame` en `host/src/video.rs` y en `viewer/src/worker/video.ts`.
- `AudioPacket` en la página: `Sound` en `viewer/src/worker/sound.ts`.

El códec y la velocidad del video siguen a los visores:

- `Viewer.Hello.codecs` enumera los códecs que decodifica la página. Para cada pantalla, `host/src/video.rs` toma el mejor códec que
  tienen los codificadores de la plataforma (`codecs()` en `host/src/<platform>/video.rs`) y todos sus visores. `Machine.VideoFormat.codec`
  indica a la página cuál recibe.
- `Congestion` en `host/src/video.rs` fija la tasa de bits a partir de los tiempos de ida y vuelta que informan los visores.
  `Viewer.VideoControl.max_kbps` es el límite que fija el botón **Datos**.

`RemoteDesk.cs` enumera estos paquetes después de `--` en los comentarios de los hosts. El programa nombra su tipo en el bloque
`_allocator` de `host/protocol/gen/machine.rs`, y un bloque editado se conserva cuando AdHocAgent genera el código de nuevo.

La conexión de la página se ejecuta en un Web Worker (`viewer/src/worker/`). La propia página mantiene la pantalla, los botones y
la entrada (`viewer/src/*.ts`). `npm run build` pone ambos en `viewer.js`, y luego pone `viewer.js` en `AdHocRemoteDesk.html`.

</details>

<a id="license"></a>

## Licencia

AdHoc RemoteDesk tiene la licencia [PolyForm Shield License 1.0.0](../../LICENSE).

Puede usarlo, modificarlo y darlo a otros para cualquier fin, salvo para ofrecer un producto que compita con él. La competencia se juzga por la función: un producto que hace el mismo trabajo compite, también cuando es gratuito.

La biblioteca de ejecución del protocolo en `host/protocol/lib` y `viewer/protocol/lib` tiene la misma licencia. El código que AdHoc generó (las carpetas `gen`) no tiene ninguna restricción. Las partes de terceros conservan sus propias licencias.

El software de terceros en el programa, la página y la aplicación, y sus licencias: [THIRD_PARTY_NOTICES.md](../../THIRD_PARTY_NOTICES.md).
