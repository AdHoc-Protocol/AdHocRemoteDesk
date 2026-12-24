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
<b>Português</b> ·
<a href="README.it.md">Italiano</a>
</p>

Veja e controle um computador ou um celular a partir de um navegador. O computador remoto pode rodar Windows, Linux, macOS ou
Android. Você não instala nada do seu lado: a página funciona no Chrome ou no Edge, em um computador, um tablet ou um celular. A
conexão é criptografada de ponta a ponta.

O AdHoc RemoteDesk é o seu próprio TeamViewer ou AnyDesk. Ele oferece a mesma ajuda à distância, mas nenhuma empresa fica no
meio. O computador remoto executa um programa (um celular executa um app) e você abre uma página. A página e o programa se
encontram sozinhos: na mesma rede, pela internet, por um relay seu ou diretamente.

| | TeamViewer, AnyDesk e semelhantes | AdHoc RemoteDesk |
|:--|:--|:--|
| Quem conecta você | os servidores da empresa, pelo ID do dispositivo | ninguém: a página e o programa se encontram diretamente, ou por um relay que você mesmo mantém |
| O que você precisa para conectar | um ID e uma senha do serviço deles | o código de conexão que o programa exibe, com o token dentro dele |
| No seu dispositivo | o aplicativo deles | uma página no Chrome ou no Edge, em um computador ou um celular: um único arquivo, `AdHocRemoteDesk.html` |

Na imagem, o seu dispositivo e o computador remoto estão cada um atrás de um roteador. A tela, o som, a área de transferência e os
arquivos chegam até você, e o seu teclado, o mouse, o toque e o microfone vão para o computador remoto.

![Você vê e controla o computador remoto a partir de um navegador, pela internet](../overview.svg)

> [!IMPORTANT]
> **O AdHoc RemoteDesk foi criado com o [AdHoc](https://github.com/AdHoc-Protocol/AdHoc-protocol), um gerador de código de rede.
> Sem o AdHoc, este projeto não existiria.**
>
> Um arquivo C# de cerca de 780 linhas, [`RemoteDesk.cs`](../../RemoteDesk.cs), na raiz do repositório, descreve toda a camada
> de rede. A partir desse arquivo, o AdHoc gera cerca de 79 000 linhas de código de rede em Rust e TypeScript.
>
> **Qualquer pessoa pode estender o protocolo e adicionar qualquer recurso em cerca de cinco minutos.** Veja [Criado com o AdHoc](#built-with-adhoc).

## O que ele faz

- **Ver e controlar.** Você vê a tela e usa o teclado, o mouse e o toque com até dez dedos. Você vê uma tela grande pixel por
  pixel, ou aplica zoom com dois dedos.
- **Som nos dois sentidos.** O seu dispositivo reproduz o som do computador remoto, e os alto-falantes do computador remoto
  reproduzem o seu microfone. O som é comprimido (Opus), por isso fica nítido mesmo pela internet.
- **Área de transferência nos dois sentidos.** Copie texto, uma imagem ou arquivos de um lado e cole no outro.
- **Arquivos nos dois sentidos.** Envie arquivos para o computador remoto, ou deixe o usuário remoto escolher um arquivo para você.
- **Sem ninguém lá.** O programa pode iniciar com o Windows como um serviço. Assim você conecta depois de uma reinicialização, na
  tela de login e nos avisos do Windows (UAC), sem ninguém no computador remoto.
- **Reiniciar e acordar.** Reinicie o computador remoto pela página e conecte de novo quando ele voltar. Acorde um computador em
  suspensão por meio de outro computador da rede dele (Wake-on-LAN).
- **Privacidade.** A tela do computador remoto fica preta para quem está sentado lá, e o mouse e o teclado dele não fazem nada,
  enquanto você trabalha (Windows).
- **O usuário remoto decide.** O usuário remoto escolhe o que os visualizadores podem fazer: controlar, usar a área de
  transferência, arquivos, som, microfone, privacidade, reinicialização.
- **Desenhar sobre a tela.** Mostre ao usuário remoto onde tocar, em vez de explicar. Suas linhas, círculos e setas desaparecem
  sozinhos.
- **Vários ao mesmo tempo.** Até 8 visualizadores podem se conectar a um computador, e um deles o controla. Uma página reúne
  vários computadores: em abas, em mosaico, flutuando, ou cada um em sua própria janela.
- **Celulares, nos dois sentidos.** Um celular Android é um computador remoto como outro qualquer. Você o vê e o controla, com
  os botões Voltar, Início e Apps recentes dele. Um celular também pode ser o seu dispositivo: a página no navegador dele
  controla um computador. Uma fileira de teclas oferece as teclas que um celular não tem (Ctrl, Alt, Win, Esc, F1-F12).
- **Nenhuma empresa no meio.** A página e o programa se encontram diretamente, ou por um relay que você mesmo mantém. Todos os
  dados entre eles são criptografados ([Noise](https://noiseprotocol.org/)), e só entra quem tem o token.
- **O código pela câmera.** O programa também mostra o código como um QR code. A página em um celular lê o QR code com a câmera
  e guarda o computador com um nome que você escolhe. Da próxima vez, um toque conecta de novo.
- **Um relay também para outros servidores.** Na opção ③, o relay pode levar ao Windows Remote Desktop, ao SSH ou a qualquer
  outra porta, em vez de ao AdHoc RemoteDesk. Aí você conecta com o programa próprio de cada servidor.

<a id="built-with-adhoc"></a>

## Criado com o AdHoc

O AdHoc RemoteDesk existe graças ao [AdHoc](https://github.com/AdHoc-Protocol/AdHoc-protocol). O AdHoc é um gerador de código
para protocolos binários. Você descreve a camada de rede de um sistema inteiro em um único arquivo C#. Depois o AdHoc gera o
código de rede nas linguagens que você selecionar.

O AdHoc RemoteDesk tem um desses arquivos, [`RemoteDesk.cs`](../../RemoteDesk.cs). Ele descreve o programa, a página, cada
mensagem entre eles e a ordem da sessão. A partir desse arquivo, o AdHoc gera:

- o código de rede do programa em Rust (o app Android usa o mesmo código),
- o código de rede da página em TypeScript,
- as mensagens binárias, pequenas na rede e idênticas byte a byte nos dois lados,
- a criptografia: o handshake Noise XX, a verificação da chave e o token,
- o transporte: WebSocket, TCP e o encontro no AdHoc Relay.

**Leia a descrição do protocolo: [`RemoteDesk.cs`](../../RemoteDesk.cs).** Ela fica na raiz do repositório. Os comentários dela
explicam cada parte, então você pode lê-la mesmo sem conhecer o AdHoc.

**Depois compare com o código gerado.** Abra a descrição e o código gerado lado a lado. Cada pack da descrição vira um struct em
Rust e uma classe em TypeScript, com os mesmos campos e os mesmos comentários:

| Em `RemoteDesk.cs` | Em Rust, para o programa | Em TypeScript, para a página |
|:--|:--|:--|
| O pack `Viewer.Hello`, o login | [`viewer_hello.rs`](../../host/protocol/gen/__/viewer_hello.rs) | [`Viewer_Hello.ts`](../../viewer/protocol/gen/__/Viewer_Hello.ts) |
| Todos os packs | [`host/protocol/gen/__/`](../../host/protocol/gen/__/) | [`viewer/protocol/gen/__/`](../../viewer/protocol/gen/__/) |
| A conexão `Session` e os estados dela | [`host/protocol/gen/session/`](../../host/protocol/gen/session/) | [`viewer/protocol/gen/Session/`](../../viewer/protocol/gen/Session/) |
| O runtime do AdHoc: sockets, WebSocket, Noise, o relay | [`host/protocol/lib/`](../../host/protocol/lib/), [`host/src/lib_extra/`](../../host/src/lib_extra/) | [`viewer/protocol/lib/`](../../viewer/protocol/lib/) |

| Parte | Linhas | Quem escreve |
|:--|--:|:--|
| `RemoteDesk.cs`, a descrição da camada de rede, com os comentários | cerca de 780 | uma pessoa |
| O código de rede em Rust e TypeScript | cerca de 79 000 | o AdHoc |
| A tela, o som, a entrada e a página | cerca de 25 000 | uma pessoa |

Sem o AdHoc, uma pessoa escreve o código de rede duas vezes, em Rust e em TypeScript. Depois ela precisa manter os dois em
sincronia a cada mudança, porque um único byte errado quebra a conexão. Com o AdHoc, uma mudança são algumas linhas na
descrição, e o AdHoc gera de novo o código dos dois lados.

### Adicione um recurso em cinco minutos

Qualquer pessoa pode estender o protocolo e adicionar o recurso de que precisa, em cerca de cinco minutos. Você não escreve
nenhum código de rede à mão. Por exemplo, estes são todos os passos para deixar a página enviar uma nota curta ao programa:

1. **Em [`RemoteDesk.cs`](../../RemoteDesk.cs)**, adicione uma classe para a mensagem no lado que a envia. A página envia a
   nota, então a classe vai em `Viewer`:

   ```csharp
   public class Note { [D(+256)] string text; }
   ```

2. **No mesmo arquivo**, adicione o nome `Viewer.Note` à lista do estado de sessão `Working`. Assim a página pode enviar a
   mensagem enquanto a sessão estiver aberta.
3. **Gere o código de novo** com o AdHocAgent: veja [Gerar o código do protocolo de novo](#generate). O AdHoc escreve o novo
   código para os dois lados.
4. **Envie a mensagem de um lado e receba-a no outro.** A página chama `send_Viewer_Note`. O programa adiciona o seu
   handler a `on_receive_d::Viewer_Note`.

A mensagem vai em binário e criptografada, e os dois lados verificam o tamanho dela (no máximo 256 caracteres em `text`).

**Você está criando um programa em rede próprio?** Descreva a camada de rede dele em um único arquivo e deixe o
[AdHoc](https://github.com/AdHoc-Protocol/AdHoc-protocol) escrever o código.

## Índice

| Seção | O que há nela |
|:--|:--|
| [Início rápido](#quick-start) | Baixar e instalar.<br>Controlar um computador, um celular, ou controlar a partir de um celular |
| [A primeira inicialização](#the-first-start) | O que o usuário remoto permite na primeira inicialização, em cada sistema |
| [Configurações do programa](#settings-of-the-program) | O que os visualizadores podem fazer.<br>Iniciar com o Windows: conectar sem ninguém lá |
| [Como conectar](#how-to-connect) | Qual opção é a sua.<br>Cada opção passo a passo, com imagens |
| [Quando você conecta](#when-you-connect) | Criptografia, a chave, o token |
| [Seus computadores](#your-computers) | O celular lê o QR code do código.<br>A página guarda os computadores por nome: um toque conecta |
| [Em uma sessão](#in-a-session) | A barra, o desenho, vários visualizadores, vários computadores |
| [Android](#android) | Um celular como computador remoto, o que permitir nele, um celular como seu dispositivo |
| [Opções do programa](#program-options) | Opções para um console, um script ou um serviço |
| [Segurança](#safety) | Quem pode entrar e o que é guardado onde |
| [Quando algo dá errado](#when-something-goes-wrong) | O que a página e o programa dizem, e o que fazer |
| [Limites](#limits) | O que não funciona, e onde |
| [Compilação](#building) | Para desenvolvedores |
| [Licença](#license) | A licença do produto |

<a id="quick-start"></a>

## Início rápido

<a id="download"></a>

### Baixar

Baixe os arquivos de que você precisa da [versão mais recente](https://github.com/AdHoc-Protocol/AdHocRemoteDesk/releases/latest):

| Para | Arquivo |
|:--|:--|
| O computador remoto com Windows | [`adhoc-remotedesk-windows-x64.zip`](https://github.com/AdHoc-Protocol/AdHocRemoteDesk/releases/latest/download/adhoc-remotedesk-windows-x64.zip) |
| O computador remoto com Windows de 32 bits | [`adhoc-remotedesk-windows-x86.zip`](https://github.com/AdHoc-Protocol/AdHocRemoteDesk/releases/latest/download/adhoc-remotedesk-windows-x86.zip) |
| O computador remoto com Windows em ARM | [`adhoc-remotedesk-windows-arm64.zip`](https://github.com/AdHoc-Protocol/AdHocRemoteDesk/releases/latest/download/adhoc-remotedesk-windows-arm64.zip) |
| O computador remoto com Linux | [`adhoc-remotedesk-linux-x64.tar.gz`](https://github.com/AdHoc-Protocol/AdHocRemoteDesk/releases/latest/download/adhoc-remotedesk-linux-x64.tar.gz) |
| O computador remoto com macOS, Apple silicon | [`adhoc-remotedesk-macos-arm64.tar.gz`](https://github.com/AdHoc-Protocol/AdHocRemoteDesk/releases/latest/download/adhoc-remotedesk-macos-arm64.tar.gz) |
| O computador remoto com macOS, Intel | [`adhoc-remotedesk-macos-x64.tar.gz`](https://github.com/AdHoc-Protocol/AdHocRemoteDesk/releases/latest/download/adhoc-remotedesk-macos-x64.tar.gz) |
| O celular ou tablet remoto com Android 10 ou posterior | [`AdHocRemoteDesk.apk`](https://github.com/AdHoc-Protocol/AdHocRemoteDesk/releases/latest/download/AdHocRemoteDesk.apk) |
| O seu dispositivo: um computador, um tablet, um celular | [`AdHocRemoteDesk.html`](https://github.com/AdHoc-Protocol/AdHocRemoteDesk/releases/latest/download/AdHocRemoteDesk.html): a página, em um único arquivo |

Descompacte o programa em uma pasta só dele. A biblioteca de criptografia que fica ao lado do programa é parte do programa, então
não mova a biblioteca para outro lugar. A versão publicada também tem `SHA256SUMS.txt`, com o SHA-256 de cada arquivo, para conferir
um download. Você também pode compilar todos os arquivos por conta própria, veja
[Compilação](#building).

Você precisa apenas do Windows Remote Desktop, do SSH ou de outra porta por um relay, sem o AdHoc RemoteDesk? Então os pequenos
scripts do [AdHoc Relay](https://github.com/AdHoc-Protocol/AdHocRelay#any-port-of-the-server) fazem isso sozinhos, e você não
instala mais nada. O programa `adhoc-remotedesk` também pode fazer o mesmo: veja [O relay para outros servidores](#relay).

<a id="macos-not-opened"></a>
No macOS, o `adhoc-remotedesk` baixado com um navegador não inicia com um clique duplo: o macOS mostra **"adhoc-remotedesk" Not Opened: Apple could not verify "adhoc-remotedesk" is free of malware** (o aviso informa que a Apple não conseguiu verificar se o programa está livre de malware).

<details>
<summary>macOS: como iniciar o programa</summary>

O navegador marca cada arquivo que baixa. O macOS só abre um programa marcado quando ele é assinado com um Apple Developer ID.
Mas o `adhoc-remotedesk` não é assinado.

O modo mais simples é baixar o programa com o Terminal, e não com um navegador. O `curl` não marca o que baixa, então o macOS não
impede o programa. Uma única linha baixa o programa, descompacta e inicia:

- Apple silicon (M1, M2 e posteriores):

  ```bash
  mkdir -p ~/adhoc-remotedesk && cd ~/adhoc-remotedesk && curl -L https://github.com/AdHoc-Protocol/AdHocRemoteDesk/releases/latest/download/adhoc-remotedesk-macos-arm64.tar.gz | tar -xz && ./adhoc-remotedesk
  ```

- Intel:

  ```bash
  mkdir -p ~/adhoc-remotedesk && cd ~/adhoc-remotedesk && curl -L https://github.com/AdHoc-Protocol/AdHocRemoteDesk/releases/latest/download/adhoc-remotedesk-macos-x64.tar.gz | tar -xz && ./adhoc-remotedesk
  ```

Para iniciar o programa da próxima vez, digite `~/adhoc-remotedesk/adhoc-remotedesk` no Terminal. Ou dê um clique duplo em
`adhoc-remotedesk` na pasta `adhoc-remotedesk` dentro da sua pasta pessoal. A mesma linha de novo atualiza o programa para a
versão mais recente.

Se você já baixou o programa com um navegador, pressione **Done** (Concluído) na mensagem. Depois use um destes modos:

- Remova a marca da pasta do programa. Isso remove a marca do programa e da biblioteca dele de uma só vez. No Terminal, digite
  `xattr -dr com.apple.quarantine ` com um espaço no final, arraste a pasta do programa para a janela e pressione **Return**:

  ```bash
  xattr -dr com.apple.quarantine ~/Downloads/adhoc-remotedesk-macos-arm64
  ```

- Ou, sem o Terminal, abra Ajustes do Sistema > Privacidade e Segurança. Na parte de baixo, em **"adhoc-remotedesk" was blocked**
  (o aviso informa que o programa foi bloqueado), pressione **Open Anyway** (Abrir Mesmo Assim) e digite a sua senha. Depois o macOS
  pode impedir a biblioteca de criptografia da mesma forma: faça o mesmo mais uma vez para a biblioteca.

❌ No macOS recente, um clique com o botão direito e **Open** (Abrir) já não deixa um programa passar.

</details>

### Instalar

Os arquivos de [Baixar](#download) rodam como estão, então um instalador não é necessário. Cada sistema também tem um instalador
ou um script que coloca o programa no lugar e o inicia com a sua sessão. Os códigos-fonte deles estão na pasta
[`packaging`](../../packaging).

**Windows.** Baixe `adhoc-remotedesk-windows-x64-setup.exe` e execute-o como administrador. Para o Windows de 32 bits, use
`adhoc-remotedesk-windows-x86-setup.exe`. Para o Windows em ARM, use `adhoc-remotedesk-windows-arm64-setup.exe`. O instalador não
é assinado, então o SmartScreen pode mostrar **O Windows protegeu o computador** (**Windows protected your PC**): pressione
**Mais informações** (**More info**) e depois **Executar assim mesmo** (**Run anyway**). O instalador:

- copia o programa e a biblioteca dele para `C:\Program Files\AdHoc RemoteDesk` e adiciona uma entrada no menu Iniciar. A
  entrada pede direitos de administrador a cada início, porque o programa guarda a sua chave ao lado de si mesmo;
- adiciona uma regra no Firewall do Windows para a porta TCP e UDP `8765` nas redes privadas e de domínio. O Windows só pergunta sobre o
  firewall quando um usuário inicia o programa. Um serviço não recebe essa pergunta, por isso precisa da regra;
- se você pedir, cria o serviço ([Iniciar com o Windows](#start-with-windows)).

O desinstalador remove o programa, o serviço e a regra. Ele mantém a chave e as configurações. Pressione **Yes** (Sim) quando ele
perguntar se deve excluí-las também. Para mudar a porta da regra, execute `firewall.ps1` da pasta do programa como administrador,
por exemplo `powershell -ExecutionPolicy Bypass -File firewall.ps1 -Action Add -Port 9000`.

Para uma instalação ou desinstalação silenciosa, use estas opções. `/TASKS` informa as tarefas a executar: `firewall`, `service`,
`elevate`, `desktopicon`.

```text
adhoc-remotedesk-windows-x64-setup.exe /VERYSILENT /SUPPRESSMSGBOXES /NORESTART /TASKS="firewall,service"
"C:\Program Files\AdHoc RemoteDesk\unins000.exe" /VERYSILENT /SUPPRESSMSGBOXES /NORESTART /PURGE
```

`/PURGE` exclui também a chave e as configurações. Não use `/DIR`: o serviço sempre roda a partir de
`C:\Program Files\AdHoc RemoteDesk`.

**Linux.** No Debian e no Ubuntu, baixe `adhoc-remotedesk-linux-x64.deb` e instale-o. Depois inicie o programa ou ative o serviço
dele:

```bash
sudo apt install ./adhoc-remotedesk-linux-x64.deb
adhoc-remotedesk
systemctl --user enable --now adhoc-remotedesk
```

O serviço é um serviço do usuário, não do sistema. Ele inicia com a sua sessão gráfica, porque o programa captura a tela e a
entrada dessa sessão. Um serviço do sistema não tem sessão e não consegue fazer isso. Em um computador onde ninguém fica sentado,
ative o login automático do desktop. O código para enviar está em `journalctl --user -u adhoc-remotedesk`. Coloque as
[opções](#program-options) em `~/.config/adhoc-remotedesk/options`, em uma única linha, como
`ADHOC_OPTIONS=--relay Tr7kQ2xZp4Lm9sWd>router.example.org:40000>`. O programa guarda a sua chave e as configurações em
`~/.local/share/adhoc-remotedesk`. Para outras distribuições, descompacte `adhoc-remotedesk-linux-x64.tar.gz` e execute
`./install.sh` na pasta dele. Ele instala para você, ou para todos os usuários com `sudo`. Ele só ativa o serviço com `--enable`.

**macOS.** Descompacte `adhoc-remotedesk-macos-arm64.tar.gz` (ou `-x64`, para Intel) e execute `./install.sh` na pasta dele. Ele
coloca o programa em `~/Library/Application Support/AdHoc RemoteDesk` e adiciona um agente que inicia no login. Ele só inicia o
agente com `--enable`. A primeira inicialização precisa das permissões de
[A primeira inicialização](#the-first-start): **Gravação de Tela** e **Acessibilidade**.

### Controlar um computador

Estes passos conectam você quando o computador remoto e o seu dispositivo estão na mesma casa ou no mesmo escritório.

1. **No computador remoto**, dê um clique duplo em `adhoc-remotedesk` (`adhoc-remotedesk.exe` no Windows). O programa abre a
   janela dele e pergunta como você vai conectar.
2. **No computador remoto**, pressione o número da opção: **1** para uma mesma casa ou escritório. A tecla sozinha é a resposta,
   então não pressione **Enter** depois dela.

   ```text
    🧭 How will the viewer reach this computer?

       1  🏠  From this network   the same home or office
       2  🌍  From the internet   this computer or its router has a public address
       3  🤝  Relay               AdHoc Relay on a router of yours
       4  ⚡  Direct              nothing to set up

    Press 1, 2, 3 or 4 › 1  🏠 From this network
   ```

   O programa mostra o código em uma moldura e o coloca na área de transferência. O código contém tudo o que a página precisa: o
   endereço, a porta e, depois de `/`, o token.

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

3. **No computador remoto**, cole o código em uma mensagem e envie para quem vai conectar.
4. **No seu dispositivo**, abra `AdHocRemoteDesk.html` no Chrome ou no Edge.
5. **No seu dispositivo**, pressione o número que o computador remoto pressionou, aqui **1**.
6. **No seu dispositivo**, cole o código, como chegou, no campo sobre a seta que vem do computador remoto. Esse campo tem o rótulo
   **O código dele chega até você: cole aqui**.

   A página conecta na hora, e você não pressiona mais nada. Um código que você digita à mão conecta quando você pressiona **Enter**.

Depois que você cola o código, a página fica assim:

![Opção 1 na página: o código está colado, e a página alcança o computador remoto na mesma rede](../page-1-ready.svg)

A imagem mostra o que acontece na opção que você escolheu. Ela desenha o seu computador, o computador remoto, os roteadores deles
e o que há entre eles: uma casa para uma rede, ou uma nuvem para a internet. As cores mostram o estado de cada parte:

- **Laranja**: a página espera por esta parte.
- **Azul**: esta parte está a caminho, e a luz corre ao longo do trajeto dela.
- **Verde**: esta parte está pronta, e pulsos correm nos dois sentidos ao longo do trajeto dela.
- **Esmaecido**: esta parte falhou, e o pulso dela para. As palavras ao lado dizem o que verificar.

As opções ②, ③ e ④ em [Como conectar](#how-to-connect) mostram as próprias imagens. Na página, sob a imagem, **O que acontece, em detalhe**
abre o registro de cada passo: os endereços, os tempos e as respostas dos servidores STUN.

❌ O endereço sozinho não basta, porque sem o token o computador remoto não deixa ninguém entrar. Envie o código inteiro, ou o
endereço e o token juntos.

A janela do programa lembra a sua resposta, então da próxima vez **Enter** é suficiente. Na opção ③ você cola o código do relay
só uma vez: o código único que a página do AdHoc Relay copia, como `Tr7kQ2xZp4Lm9sWd👉router.example.org:40000👉`. Depois disso, o
programa o oferece de novo. O programa guarda o que lembra em `adhoc-remotedesk.settings`, ao lado do programa. A janela fica
aberta enquanto o programa roda, e fechar a janela encerra o programa.

Isso é tudo quando os dois estão na mesma casa ou no mesmo escritório. Para outra rede, veja [Como conectar](#how-to-connect), que
explica quatro opções.

### Controlar um celular

1. **No celular**, instale `AdHocRemoteDesk.apk` e abra-o. O Android pede uma vez para permitir apps desta origem.
2. **No celular**, escolha a opção, como em um computador, e pressione **Show this screen**.
3. **No celular**, na janela do Android, escolha **a tela inteira** e pressione **Iniciar**.
4. **No celular**, envie o código para quem vai conectar. O código fica na área de transferência do celular na hora, e **Share**
   sob o código o entrega a um mensageiro.
5. **No seu dispositivo**, abra a página, pressione o número da opção e cole o código. Você vê a tela do celular.
6. **No celular, uma única vez**, o usuário remoto permite duas coisas nas configurações do celular. Depois você pode controlar o
   celular e desenhar sobre ele. Veja [O que permitir no celular](#what-to-allow-on-the-phone).

### Controlar a partir de um celular

Abra `AdHocRemoteDesk.html` no Chrome do seu celular ou tablet e cole o código do computador remoto, como em um computador.

Se você estiver ao lado do computador remoto, o celular pode ler o código com a câmera:

1. **No seu celular**, pressione **📷 Escanear** ao lado do campo do código.
2. **No seu celular**, aponte a câmera para o QR code que o programa mostra sob o código.
3. **No seu celular**, a página pergunta **Que computador é este?**: digite um nome. A página guarda o computador com esse nome,
   veja [Seus computadores](#your-computers).

Em um celular, a barra se ajusta à tela estreita, os seus dedos funcionam como toque e dois dedos fazem zoom. Veja
[Um celular como seu dispositivo](#a-phone-as-your-device).

<a id="the-first-start"></a>

## A primeira inicialização

Em alguns sistemas, o usuário remoto precisa permitir o compartilhamento da tela na primeira inicialização. O Android pergunta de novo a cada inicialização:

| Sistema do computador remoto | O que o usuário remoto faz |
|:--|:--|
| Windows | Nada.<br>Quando o Windows perguntar se o `adhoc-remotedesk` pode receber conexões, permite |
| Linux com X11 | Nada |
| Linux com Wayland | Permite compartilhar a tela e a entrada na caixa de diálogo do desktop.<br>O programa lembra a resposta |
| macOS | Ativa **Gravação de Tela** e **Acessibilidade** para o programa em Ajustes do Sistema > Privacidade e Segurança.<br>Depois inicia o programa de novo |
| Android | Permite mostrar a tela a cada inicialização, porque o Android pergunta sempre.<br>Uma única vez: ativa o controle nas configurações de acessibilidade e deixa o app aparecer sobre outros apps, para as marcas que você desenha |

<a id="settings-of-the-program"></a>

## Configurações do programa

Na janela do programa, na primeira pergunta, pressione **5** para as configurações. Pressione um número para ativar ou desativar
um item, ou **9** para um novo token. Pressione **Enter** para voltar. O programa guarda as configurações e o token em
`adhoc-remotedesk.settings`, ao lado do programa.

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

**O que o visualizador pode fazer (1-7).** O que o usuário remoto desativa (⛔), o programa recusa, e a página não oferece. Com
o **1** desativado, você só assiste. Em um console ou um script, `--deny` faz o mesmo (veja [Opções do programa](#program-options)).
Se o serviço executa o programa, ele aceita uma mudança quando você o desativa e ativa de novo com o **8**.

**Browse (0)** (navegar). Este item começa desativado. Quando está ativado, um visualizador que controla o computador pode usar o
painel de arquivos da página: ele abre os discos e as pastas do computador, cria uma pasta, leva arquivos e pastas dele e escolhe
a pasta para os arquivos que envia. Browse só funciona quando o item **3** está ativado. O programa lê e grava com os direitos
do usuário no console. Em um console ou um script, `--allow browse` faz o mesmo.

**Change (m)** (alterar). Este item começa desativado. Quando está ativado, um visualizador que controla o computador também pode
renomear, mover, copiar e excluir os arquivos e as pastas que vê no painel de arquivos. Change só funciona quando **Browse**
está ativado, e o menu avisa quando não está. Excluir coloca o item na lixeira do usuário no console e nunca o exclui de vez. Em
um console ou um script, `--allow browse,modify` faz o mesmo.

<a id="file-activity"></a>
**File activity (f)** (atividade de arquivos). O programa imprime uma linha para cada evento de arquivo, em inglês em todos os idiomas: a hora (horas,
minutos, segundos), o visualizador, o caminho completo, o tamanho e o resultado. Os eventos são: uma pasta listada, um arquivo recebido,
um arquivo enviado, uma pasta criada, um item renomeado, movido, copiado ou excluído, uma colagem de arquivos e cada recusa.
Quando um visualizador sai, ou deixa de controlar o computador, o programa imprime a soma da atividade de arquivos dele: quantas
pastas, arquivos e bytes, e quantas recusas. O programa guarda as últimas 5000 linhas. Pressione **f** neste menu, ou **F**
enquanto o programa roda, para imprimi-las de novo. Um nome que um visualizador escolheu é mostrado limpo: um caractere de
controle, um caractere que inverte o texto e uma quebra de linha aparecem como um caractere de substituição, então um nome não
consegue criar uma linha falsa. O programa escreve essas linhas somente na janela dele. O serviço do Windows não tem janela, então
as linhas se perdem ali, e o programa não guarda nenhum arquivo delas. Em um serviço, o registro do serviço tem as outras notícias.

<a id="start-with-windows"></a>
**Start with Windows (8)** (iniciar com o Windows), somente no Windows. O programa se torna um serviço do Windows. Então:

- Ele inicia com o Windows, antes de qualquer pessoa fazer login, e inicia de novo sozinho se parar.
- Você vê e controla a tela de login e os avisos do Windows (UAC). **Ctrl+Alt+Del** no menu ⋯ também funciona.
- Ele usa o token que o programa guarda, então o código continua o mesmo de um início para o seguinte.
- Você pode reiniciar o computador remoto pela página e conectar de novo quando ele voltar, sem ninguém lá.

Para ativar:

1. **O usuário remoto** escolhe primeiro a opção (**1**, **2**, **3** ou **4**) e inicia o programa uma vez. O serviço o inicia
   com essa opção.
2. **O usuário remoto** pressiona **5**, depois **8**, e confirma no aviso do Windows.
3. **O programa** se copia para `C:\Program Files\AdHoc RemoteDesk` e cria o serviço ali. Ele mostra o código e o coloca na área
   de transferência.
4. **O usuário remoto** envia o código a você uma única vez. Ele continua o mesmo depois de uma reinicialização.

Para desativar, pressione **5** e depois **8** de novo. O serviço escreve o que faz em `adhoc-remotedesk-service.log`, em
`C:\Program Files\AdHoc RemoteDesk`.

✅ O código continua o mesmo depois de uma reinicialização na opção ③ com uma [porta fixa](#way-3), na opção ①, e na opção ② quando o endereço não
muda.

❌ A opção ④ com dois códigos precisa de alguém no computador remoto para colar o código da página, então não funciona sem ninguém lá.

<a id="new-token"></a>
**New token (9)** (novo token). O programa cria o token dele na primeira inicialização e o guarda, então o token no código não
muda. Pressione **9** quando os códigos entregues antes não devem mais deixar ninguém entrar. O programa cria um novo token e
mostra o novo código na próxima inicialização. Se o serviço executa o programa, desative e ative o serviço de novo com o **8**.

<a id="how-to-connect"></a>

## Como conectar

Há quatro formas de conectar. A que funciona para você depende de onde estão o computador remoto e o seu dispositivo. Encontre o
seu caso nesta tabela:

| Opção | Quando usar | O que configurar | O código que você cola na página |
|:--|:--|:--|:--|
| [1️⃣ Mesma rede](#way-1) | Os dois dispositivos estão na mesma casa, no mesmo escritório ou no mesmo Wi-Fi | Nada | `192.168.1.20:8765/K7QM2XHP9RTA4WZD8CNE-24NDRCK9` |
| [2️⃣ Pela internet](#way-2) | O computador remoto tem um endereço público, ou o roteador dele encaminha uma porta para ele | Uma porta encaminhada | `203.0.113.7:8765/K7QM2XHP9RTA4WZD8CNE-24NDRCK9` |
| [3️⃣ Pelo AdHoc Relay](#way-3) | Os dois dispositivos estão atrás de NAT, e ninguém pode encaminhar uma porta | Um relay, uma única vez | `router.example.org:41933/K7QM2XHP9RTA4WZD8CNE-24NDRCK9` |
| [4️⃣ Direta](#way-4) | Os dois dispositivos estão atrás de NAT, e você não tem um relay | Nada | `203.0.113.7:8765/K7QM2XHP9RTA4WZD8CNE-24NDRCK9` quando o roteador do computador remoto abre uma porta.<br>Senão `rd1a.…`, a resposta do programa ao código da sua página |

Nas opções ①-③, e na opção ④ com um código, o seu dispositivo disca para o computador remoto. Na opção ④ com dois códigos, a
página e o programa se procuram mutuamente.

Toda opção precisa do token. Nas opções ①-③, e na opção ④ com um código, o token está no código, depois de `/`. Cole o código
inteiro na página, exatamente como o programa o imprimiu. Na opção ④ com dois códigos, a resposta do programa carrega o token.

O app do celular oferece as mesmas quatro opções, como blocos. Os passos são os mesmos, mas no celular o usuário remoto toca em
**Show this screen** em vez de iniciar o programa. O app coloca o código na área de transferência do celular, e **Share** também o envia.

✅ Você pode querer conectar mais tarde, horas ou dias depois de receber o código. Então o computador remoto precisa continuar
ligado, com o programa rodando. Enquanto o programa roda, ele impede sozinho que o computador entre em suspensão. A tela pode
escurecer, e isso não interrompe o programa. Uma suspensão pedida à mão, ou uma tampa fechada, ainda coloca o computador em
suspensão, e um computador em suspensão não deixa ninguém entrar: o [Wake-on-LAN](#your-computers) pode acordá-lo.

<a id="way-1"></a>

### 1️⃣ Mesma rede

Use esta opção quando o seu dispositivo e o computador remoto estão na mesma rede: uma casa, um escritório ou um Wi-Fi.

1. **O usuário remoto** inicia `adhoc-remotedesk` e pressiona **1**. O programa imprime o código para esta rede e o coloca na área
   de transferência, por exemplo `192.168.1.20:8765/K7QM2XHP9RTA4WZD8CNE-24NDRCK9`.
2. **O usuário remoto** envia o código a você. O token está nele.
3. **Você** pressiona **1** na página e cola o código no campo sobre a seta dela. A página conecta.

Se o computador remoto está em várias redes (um cabo e Wi-Fi, ou uma VPN), o programa imprime o endereço dele em uma delas. Para
encontrar o endereço dele em outra rede:

- **Windows**: execute `ipconfig` em um terminal e encontre a linha `Endereço IPv4` (`IPv4 Address` no Windows em inglês), como `192.168.1.20`.
- **Linux**: execute `ip -4 addr` e encontre a linha `inet` do Wi-Fi ou do cabo.
- **macOS**: abra Ajustes do Sistema > Rede > a conexão em uso > Detalhes.

Se o seu dispositivo está nessa outra rede, o usuário remoto coloca esse endereço no código, no lugar do impresso.

✅ Quando o Windows perguntar se o `adhoc-remotedesk` pode receber conexões, o usuário remoto permite para as redes privadas.

❌ Um Wi-Fi de visitantes muitas vezes mantém os dispositivos isolados uns dos outros: use o Wi-Fi principal.

<a id="way-2"></a>

### 2️⃣ Pela internet

Use esta opção quando o computador remoto pode ser alcançado em um endereço público. Pode ser o endereço do próprio computador,
como tem um servidor alugado. Ou pode ser o endereço do roteador dele, que repassa a porta 8765 para o computador.

1. **No roteador do computador remoto**, abra a página web dele (em geral `http://192.168.1.1`). Encaminhe a porta TCP `8765` para
   o endereço do computador remoto, como `192.168.1.20`. O menu se chama Port Forwarding, Virtual Servers ou NAT.
2. **Encontre o endereço público.** O roteador o mostra na página de status. Ou abra qualquer site de "qual é o meu IP" no
   computador remoto.
3. **O usuário remoto** inicia `adhoc-remotedesk`, pressiona **2** e permite o programa no firewall, também para as redes públicas.
4. **O programa** pergunta o endereço público a um servidor STUN. Depois imprime o código com esse endereço e o coloca na área de
   transferência.
   Se nenhuma resposta chegar, o programa imprime o código com `<public address>` nele. O usuário remoto coloca no lugar o endereço
   do passo 2: `203.0.113.7:8765/K7QM2XHP9RTA4WZD8CNE-24NDRCK9`.
5. **O usuário remoto** envia o código a você.
6. **Você** pressiona **2** na página e cola o código no campo sobre a seta dela. A página conecta.

✅ Um servidor com endereço público não precisa de roteador. Só a porta 8765 precisa estar aberta no firewall dele.

Se o roteador do computador remoto não deixa a página entrar, a página marca o computador remoto como não alcançado. Ela
pergunta `não alcançado: a porta está redirecionada no roteador dele, e o endereço é público?`

![Opção 2: o roteador do computador remoto não deixa a página entrar, e a página diz o que verificar](../page-2-broken.svg)

❌ Às vezes o provedor não dá ao roteador um endereço público próprio (CGNAT). Então o endereço na página do roteador é diferente
do endereço que o "qual é o meu IP" mostra, e o encaminhamento não pode funcionar. Use a opção ③.

<a id="way-3"></a>

### 3️⃣ Pelo AdHoc Relay

Use esta opção quando o computador remoto e o seu dispositivo estão atrás de NAT, e ninguém pode encaminhar uma porta.
Nenhum dos dispositivos precisa de um endereço público nem de uma porta encaminhada. Os dois só precisam alcançar um relay: um
roteador OpenWrt ou um servidor Linux com o [AdHoc Relay instalado](https://github.com/AdHoc-Protocol/AdHocRelay#install). O
relay junta os dois dispositivos.

**O que você precisa: um código do relay.** O dono do relay dá ao usuário remoto um código com tudo o que o programa precisa:

- a senha do relay, ou uma chave,
- o endereço do relay,
- a porta de pedidos do relay.

Por exemplo, `Tr7kQ2xZp4Lm9sWd👉router.example.org:40000👉`. No roteador, a página do AdHoc Relay copia o código: **Ports** e depois
**Copy**. Em um computador Linux, `sudo adhoc-relay lines` o imprime.

O programa aceita qualquer [código do AdHoc Relay](https://github.com/AdHoc-Protocol/AdHocRelay#the-lines). A primeira forma é
**① Uma porta dada a cada início**, para um relay cujo endereço não muda:

```text
Tr7kQ2xZp4Lm9sWd👉router.example.org:40000👉
```

Com este código, o programa reserva (bind) uma porta com a senha a cada início. Como resultado, o código que ele envia a você,
`router.example.org:41933/…`, é diferente a cada início.

**Uma porta dinâmica ou uma porta fixa.** O relay dá ao programa a porta de encontro dele de duas maneiras:

- **Uma porta dinâmica**: o código do relay tem a senha do relay. O programa recebe uma nova porta a cada início, então o usuário
  remoto envia a você um novo código a cada vez.
- **Uma porta fixa**: o código do relay tem a chave de uma [porta fixa](https://github.com/AdHoc-Protocol/AdHocRelay#fixed-ports),
  que o dono do relay fornece. O programa recebe a mesma porta a cada início, então o código continua o mesmo. Você conecta a essa
  porta sempre de novo e alcança sempre o mesmo computador.

✅ Use uma porta fixa com o programa [iniciado pelo Windows como serviço](#start-with-windows). Assim você pode reiniciar o
computador remoto e conectar de novo sem ninguém lá. Depois da reinicialização, o serviço inicia o programa, e o código é o mesmo.

<details>
<summary>Outras formas do código do relay e as regras dele</summary>

**② Uma [porta fixa](https://github.com/AdHoc-Protocol/AdHocRelay#fixed-ports)**, a mesma forma com a chave dessa porta:

```text
Fx2pL8wNq7Rk3mZa👉router.example.org:40000👉
```

O programa reserva a porta com a chave na porta de pedidos, e o relay responde com a porta dessa chave. Como resultado, o código que o
programa envia a você, `router.example.org:41000/…`, tem o mesmo endereço e a mesma porta a cada início. A chave de um
[usuário](https://github.com/AdHoc-Protocol/AdHocRelay#users) vai no mesmo lugar, em vez da senha.

**③ O endereço do relay [muda](https://github.com/AdHoc-Protocol/AdHocRelay#a-relay-whose-address-changes)**:

```text
Tr7kQ2xZp4Lm9sWd🌐Rk8mP2qLx3Vb7NtY👉198.51.100.9:40000🌐40000👉
```

Aqui o 🌐 vem depois da senha, em vez do 👉. Ele diz ao programa para ler o endereço do relay:

- Entre os sinais 🌐: uma chave de leitura, 👉, e o relay que guarda o endereço, com a porta dele. Você também pode colar ali, como
  está, o código que o relay de um endereço fixo deu para este relay: `✏️Wk3vB9xQm5Tz2Lpe👀Rk8mP2qLx3Vb7NtY👉198.51.100.9:40000`.
  O programa guarda a chave de leitura e o relay, e deixa de fora a chave de escrita.
- Depois do último 🌐: a porta de pedidos do relay, 40000.

💡 Quando você informa o relay só pelo endereço dele, o programa mostra esta forma uma vez, sob o código que envia a você, com a
porta de pedidos preenchida.

O programa lê o endereço em 198.51.100.9, porta 40000. Ele lê o endereço de novo a cada 30 segundos e o acompanha. Quando o
código nomeia vários relays que guardam o endereço, cada um entre os sinais 🌐 dele, o programa os consulta em sequência.

O código que ele envia a você não muda quando o endereço muda:

```text
🌐Rk8mP2qLx3Vb7NtY👉198.51.100.9:40000🌐41933👉/K7QM2XHP9RTA4WZD8CNE-24NDRCK9
```

A cada conexão, a página lê o endereço em 198.51.100.9 por HTTP e depois conecta a ele na porta 41933. Para isso, o relay que
guarda o endereço precisa responder por HTTP: nesse relay, **Settings > Ports > Reads over HTTP** (**Leituras por HTTP**)
([Uma leitura a partir de um navegador](https://github.com/AdHoc-Protocol/AdHocRelay#a-read-from-a-browser)). Isso vem desativado
por padrão. O programa faz uma leitura por HTTP antes de mostrar o código. Quando nenhum relay responde, o código é
`<its address now>:41933/…`, e um novo código vem quando o endereço muda. O programa diz como manter um único código.

Com a chave de uma porta fixa em vez da senha, a porta no código é 41000, a cada início.

✗ Uma página que vem por HTTPS não consegue ler por HTTP. Para uma página assim, o programa mostra um segundo código, com o
endereço de agora.

**As regras do código.** O código do relay tem uma única forma para todo programa que o aceita: este programa, os scripts de
servidor do AdHoc Relay e qualquer outro programa. Cada programa lê o código do mesmo modo:

- Uma senha ou uma chave tem 16 letras e dígitos.
- O relay é um nome ou um endereço IPv4.
- Uma porta é 1…65535, sem zeros à frente. Quando o código não nomeia nenhuma porta, a porta é 40000.
- Você pode omitir o 👉 no final.
- Você pode digitar 👉 e 🌐 como `>` e `@`, como os casos de `lines.tsv` são escritos. O programa guarda e mostra os emojis.

Todos os casos estão em [`docs/lines.tsv` do AdHoc Relay](https://github.com/AdHoc-Protocol/AdHocRelay/blob/main/docs/lines.tsv).
`host/src/lines.tsv` é uma cópia desse arquivo, e o programa lê cada caso como o arquivo diz. O encontro em si vem do runtime do
AdHoc com o qual o protocolo é gerado (`host/protocol/lib/network/TCP/relay.rs`). Para as mesmas chaves, o programa envia ao relay
os mesmos bytes que [`docs/vectors.tsv`](https://github.com/AdHoc-Protocol/AdHocRelay/blob/main/docs/vectors.tsv) mostra.

</details>

**Os passos:**

1. **O usuário remoto** inicia `adhoc-remotedesk` e pressiona **3**.
2. O programa pergunta a que o relay leva. **O usuário remoto** pressiona **1**, AdHoc RemoteDesk. Para **2** (Windows Remote
   Desktop) e **3** (outra porta), veja [O relay para outros servidores](#relay).
3. Na primeira vez, o programa pede o relay. **O usuário remoto** cola o código do relay, como o dono dele o deu.
4. **O programa** mostra um código para você, o coloca na área de transferência e fica esperando você na hora.
5. **O usuário remoto** envia o código a você, com o token nele, por chat ou e-mail.
6. **Você** pressiona **3** na página e cola o código inteiro, como chegou, no campo sobre a seta dela. A página conecta.

No passo 3, depois que o usuário remoto cola o código do relay, o programa não pergunta mais nada. O programa lembra o código,
então da próxima vez **Enter** é suficiente. No passo 4, o programa mostra isto:

```text
 📨 Send this line to whoever connects:
    ╭──────────────────────────────────────────────────────────╮
    │  router.example.org:41933/K7QM2XHP9RTA4WZD8CNE-24NDRCK9  │
    ╰──────────────────────────────────────────────────────────╯
 📋 It is in your clipboard already: just paste it into a message.

 👀 Waiting for whoever connects…
```

Enquanto a página conecta, ela desenha o caminho da conexão: até o relay pela internet e de volta para baixo até o computador
remoto:

![Opção 3 na página: o código sobe até o relay pela internet e desce de novo até o computador remoto](../page-3-connecting.svg)

**Por onde vão os dados.** Primeiro, a página e o programa se encontram no relay. Os dados passam pelo relay no kernel dele, como
uma porta encaminhada. Depois a página e o programa tentam se encontrar diretamente, sem passar pelo relay. Eles fazem isso como
na [opção ④](#way-4), mas enviam os dois códigos dentro da sessão criptografada, então ninguém envia códigos à mão:

- Quando eles se encontram, a sessão passa para o caminho direto, e o relay não carrega nada.
- Quando eles não conseguem se encontrar, por exemplo atrás de dois NATs simétricos, a sessão fica no relay.
- Quando 2 encontros desta página, ou 8 encontros de todas as páginas, estão em andamento, o programa não inicia outro, e a sessão
  fica no relay.
- Quando o caminho direto cai, a página conecta pelo relay de novo e tenta o caminho direto outra vez.
- Enquanto a sessão está no caminho direto, o ponteiro e o som podem ir como datagramas: veja [O canal de
  datagramas](#way-4-datagrams).

A barra da página mostra o caminho de agora: **Direta** ou **Pelo relay**.

✅ O usuário remoto envia o código em uma mensagem privada, porque quem tem o código pode tentar o token que está nele.

**Outras formas de informar o relay.** O usuário remoto também pode digitar só o endereço do relay. Então o programa pede a senha
ou a chave (16 caracteres). Em um console ou um script, use este comando:

```text
adhoc-remotedesk --relay 'Tr7kQ2xZp4Lm9sWd👉router.example.org:40000👉'
```

Coloque o código do relay entre aspas. Sem aspas, um `>` digitado no lugar de 👉 é um redirecionamento do shell. Use aspas simples
no PowerShell e nos shells do Linux e do macOS, e aspas duplas no `cmd`.

No celular, cole o código do relay no campo do relay. O app move a senha ou a chave para o campo próprio dela.

**Por quanto tempo o código funciona.** O código funciona enquanto o programa roda: dias ou semanas, mesmo sem ninguém no computador
remoto. Depois de iniciar, o programa não precisa de mais nada, e ninguém precisa pressionar nada lá.

Enquanto o programa espera, ele mantém uma porta no relay (reserva a porta, em inglês bind) e a mantém aberta com knocks
(pequenos pacotes). Depois de cada encontro, o programa envia knocks de novo na hora e espera na mesma porta. Se a conexão cair, a
página disca para o mesmo código de novo e encontra o computador remoto ali. Um segundo visualizador também usa o mesmo código.

Estas situações encerram o código, ou dão um novo:

- **O programa para, ou o computador remoto entra em suspensão.** O relay guarda a porta por um minuto depois do último knock
  (a configuração Hold do AdHoc Relay, `wait`). Depois ele dá a porta a outros. O programa impede sozinho que o computador entre em
  suspensão, mas uma suspensão pedida à mão, ou uma tampa fechada, ainda o coloca em suspensão.
- **O relay reinicia, ou a senha dele muda.** O programa reserva a porta de novo sozinho, com o mesmo id (8 bytes aleatórios que
  ele escolhe ao iniciar). Se o relay não deu a porta a mais ninguém nesse meio-tempo, o código continua. Se deu, o programa
  imprime um novo código.
- **O programa inicia de novo.** Um novo início recebe uma nova porta, e portanto um novo código. Mas quando o programa inicia de
  novo como administrador, ele reserva com o mesmo id e mantém a porta e o código. Com uma porta fixa, o código continua também
  em um novo início.

Quando o programa imprime um novo código, ele também o coloca na área de transferência. O usuário remoto envia o novo código a
você de novo.

<details>
<summary>Quando o programa reserva a porta de novo sozinho</summary>

Estas mudanças não encerram o código, porque o programa reserva a porta de novo com o mesmo id:

- **O endereço do relay muda**, e o código do relay lê o endereço. O programa lê o endereço de novo a cada 30 segundos, reserva no
  novo endereço com o mesmo id e recebe ali a mesma porta. O código com 🌐 continua o mesmo: a página lê o novo endereço sozinha.
  Um código com o endereço dentro muda: o programa imprime o novo código e o coloca de novo na área de transferência, e o
  usuário remoto o envia a você de novo.
- **O endereço do computador remoto muda.** O relay recusa um knock vindo de um endereço de onde a porta não foi reservada. Então
  o programa reserva a porta de novo na hora, com o mesmo id, e recebe a mesma porta.
- **Uma reserva regular.** O programa reserva de novo com a frequência que o relay indica (a cada 30 minutos por padrão). Ele também
  reserva de novo quando a porta o recusa três vezes seguidas.

</details>

<details>
<summary>Como o encontro funciona, passo a passo</summary>

| Passo | Quem | O que acontece |
|:--|:--|:--|
| | O usuário remoto | Inicia `adhoc-remotedesk` e pressiona **3**. Na primeira vez, cola o código do relay: o relay, a senha e o endereço dele em um único código |
| ① | O programa | Reserva uma porta na porta de pedidos do relay. Ele envia o id da chave dele, o próprio id (8 bytes aleatórios deste início) e 8 bytes de HMAC. A chave gera o HMAC dos dois ids e do endereço em que o relay vê o programa.<br>A chave em si nunca é enviada.<br>O relay responde com uma porta que ninguém mais tem (`41933` no código), dada a esse id. Ou responde com a porta fixa da chave.<br>A resposta também diz com que frequência enviar knocks, quanto dura uma tentativa de discagem e com que frequência reservar de novo. A chave assina a resposta, e o programa não aceita uma resposta sem essa assinatura |
| ② | O programa | Imprime o código e o coloca na área de transferência |
| ③ | O programa | Envia um knock à porta a cada 20 segundos, mesmo enquanto disca. Um knock são 16 bytes de HMAC do id, da porta e do endereço, refeitos a cada reserva.<br>Daí em diante, o programa disca para a porta: uma tentativa de até 31 segundos depois da outra.<br>Ele disca e envia knocks de uma única porta de origem, nos momentos que o relay indicou. Como o programa disca para fora, o próprio NAT dele deixa a resposta entrar.<br>Só o endereço que enviou o knock pode esperar na porta (a partir dessa porta de origem, quando o NAT dele mantém a porta). Um estranho que encontre a porta, ou um visualizador atrás do mesmo NAT, nunca toma o lugar do programa |
| ④ | O usuário remoto | Envia o código a você, com o token nele, por chat ou e-mail |
| ⑤ | Você | Pressiona **3** na página e cola o código inteiro, como chegou, no campo sobre a seta dela. A página conecta |
| ⑥ | O relay | Junta as duas tentativas em uma única conexão, no kernel dele. Daí em diante, ele repassa os dados como uma porta encaminhada |
| ⑦ | A página e o programa | Verificam a chave e o token e depois mostram a tela: veja [Quando você conecta](#when-you-connect). O relay não lê nada, porque os dados são criptografados entre a página e o programa |
| ⑧ | A página e o programa | Enviam um ao outro os códigos de WebRTC deles dentro da sessão e tentam se encontrar diretamente. Quando se encontram, a página faz login de novo no caminho direto e deixa o relay. Quando não se encontram, a sessão fica no relay |

O [README do AdHoc Relay](https://github.com/AdHoc-Protocol/AdHocRelay#how-it-works) mostra como o relay deixa a conexão passar
pelos dois NATs.

</details>

<details>
<summary>Por que o AdHoc Relay, e não um servidor TURN ou uma VPN</summary>

| | Um servidor TURN ou uma VPN | AdHoc Relay |
|:--|:--|:--|
| Portas encaminhadas nas casas | Nenhuma | Nenhuma |
| O vídeo no caminho | Um programa no meio o recebe e o envia de novo | O kernel do relay o repassa, como uma porta encaminhada. Nenhum programa fica no meio |
| Carga no meio | Alta: cada byte | Como em uma porta encaminhada: um registro por conexão, e nada é copiado. Um roteador fraco carrega muitas conexões |
| O que o meio precisa | Um servidor dimensionado para o tráfego | Um pequeno servidor Linux, ou o roteador OpenWrt de uma casa com endereço público |
| Velocidade | O programa do relay pode ser a parte mais lenta | Só conta a rede até o relay e a partir dele. Nada espera por um programa |

</details>

<a id="relay"></a>

#### O relay para outros servidores

O relay também pode levar a outro servidor no computador remoto ou na rede dele, em vez de ao AdHoc RemoteDesk. Por exemplo, ele
pode levar ao Windows Remote Desktop, ao SSH ou a um servidor VNC. Você conecta com o programa próprio desse servidor, não com a
página. No computador remoto, o `adhoc-remotedesk` apenas junta quem chega pelo relay a esse servidor e repassa os bytes sem
alteração. A página, o token e a chave do AdHoc RemoteDesk não participam: o próprio servidor verifica quem chega.

Depois que o usuário remoto pressiona **3**, o programa pergunta a que o relay leva:

```text
 🤝 Use AdHoc Relay as the way to:
    1  🖥️  AdHoc RemoteDesk           the page of AdHoc RemoteDesk, as on the other ways
    2  🪟  Windows Remote Desktop     Remote Desktop Connection ( mstsc ): a long, strong password on the account is a must
    3  🔌  Another port               of this computer or of its network: you type which
```

| Pressione | Leva a | Você conecta com |
|:--|:--|:--|
| **1** | AdHoc RemoteDesk | A página, como acima |
| **2** | Windows Remote Desktop, na porta 3389 do computador remoto | **Conexão de Área de Trabalho Remota** (`mstsc`) no seu computador.<br>Em **Computador**, digite o código que o programa mostra, `router.example.org:41933` |
| **3** | A porta que o usuário remoto digita:<br>`22` no computador remoto, ou `192.168.1.5:5900` na rede dele | O programa desse servidor:<br>`ssh -p 41933 router.example.org`, ou um visualizador VNC em `router.example.org:41933` |

Em um console ou um script, adicione `--forward`:

```text
adhoc-remotedesk --relay 'Tr7kQ2xZp4Lm9sWd👉router.example.org:40000👉' --forward 3389
```

Então o programa mostra o código sem token, `router.example.org:41933`, e espera, como na opção ③. Depois de cada conexão, ele
espera de novo na mesma porta, pela próxima conexão ou pela mesma depois de uma interrupção.

O programa junta no máximo 64 conexões a esse servidor ao mesmo tempo. Ele fecha uma conexão que chega quando já há 64 juntas, e uma
conexão em que nenhum byte passa, em nenhum sentido, nos primeiros 60 segundos.

Com o `adhoc-remotedesk`, os dados desses servidores sempre passam pelo relay. Os scripts do AdHoc Relay se encontram diretamente
quando os dois conseguem: o [AdHoc Relay Server](https://github.com/AdHoc-Protocol/AdHocRelay#any-port-of-the-server) no computador remoto
e o [AdHoc Relay Client](https://github.com/AdHoc-Protocol/AdHocRelay#adhoc-relay-client) no seu, com o mesmo token.

✅ Para **2**, a Área de Trabalho Remota precisa estar ativada: Windows Pro ou superior, **Configurações > Sistema > Área de Trabalho Remota**.
O Windows Home não tem Área de Trabalho Remota: use **1**. Quando nada responde na porta 3389, o programa avisa ao iniciar.

✅ A conta com que você faz login precisa ter uma senha, porque a Área de Trabalho Remota não deixa entrar nenhuma conta sem
senha. Faça-a longa: veja o aviso abaixo.

✅ O computador remoto fica ligado e ativo enquanto você puder conectar. Um computador em suspensão não deixa ninguém entrar.

> [!WARNING]
> Dê à conta do Windows uma senha longa antes de usar **2**. A porta de encontro fica aberta durante todo o tempo em que o
> programa espera, e a Conexão de Área de Trabalho Remota não consegue enviar knocks. Assim, quem disca para essa porta chega ao
> login do Windows, como com a porta 3389 encaminhada em um roteador. Espere tentativas de adivinhação. Programas na internet
> tentam todas as portas de todos os endereços. Quando uma porta responde como Área de Trabalho Remota, esses programas tentam
> nomes e senhas, milhares deles, dia e noite. A senha é a única coisa que os detém:
>
> - Use para a conta uma senha longa só dela: 16 caracteres ou mais, ou quatro ou cinco palavras aleatórias. Não a use em nenhum outro lugar.
> - Não faça login com uma conta chamada Administrator, admin ou user. Esses nomes são os primeiros a serem testados.
> - Mantenha o código privado e pare o programa quando ninguém precisar dele.

O AdHoc Relay também bloqueia um endereço com mais de 5 conexões curtas (senhas recusadas) nessa porta
([Proteção contra adivinhação](https://github.com/AdHoc-Protocol/AdHocRelay#guard-against-guessing)). Mas a senha continua sendo a primeira defesa.

<a id="way-4"></a>

### 4️⃣ Direta

Use esta opção quando os dois computadores estão atrás de NAT e você não tem um relay. A página e o programa conectam diretamente,
sem ninguém entre eles. Você não instala nada, não encaminha nenhuma porta e não aluga nada.

**No computador remoto**, inicie o programa e pressione **4**. Em um console ou um script, use este comando:

```text
adhoc-remotedesk --direct
```

A quantidade de códigos que vocês trocam depende do roteador do computador remoto:

| O roteador do computador remoto | Códigos | |
|:--|:--|:--|
| Abre uma porta para o programa quando o programa pede, e tem um endereço público | Um: `endereço:porta/token`, como na opção ② | [Um código](#way-4-one) |
| Não abre nenhuma porta, ou não tem um endereço público próprio | Dois: `rd1o.…` vai para o usuário remoto, `rd1a.…` volta | [Dois códigos](#way-4-two) |

O programa descobre isso sozinho alguns segundos depois de iniciar e diz qual é o caso.

<a id="way-4-one"></a>

#### Um código: o roteador abre uma porta

O programa pede ao roteador dele que encaminhe a porta 8765 para o programa. É o encaminhamento de porta da opção ②, mas feito
pelo programa, não por uma pessoa. Os roteadores aceitam esses pedidos em três protocolos, e o programa fala todos eles: UPnP
(a maioria dos roteadores domésticos o fala), NAT-PMP e PCP. Nos mesmos protocolos, o programa pede também UDP no mesmo número de porta.

Depois o programa verifica se o endereço do roteador é público, sem um NAT do provedor antes do roteador. Quando o roteador abriu a
porta e o endereço dele é público, o programa mostra o código da opção ②:

```text
 📨 Send this line to whoever connects:
    ╭──────────────────────────────────────────────────╮
    │  203.0.113.7:8765/K7QM2XHP9RTA4WZD8CNE-24NDRCK9  │
    ╰──────────────────────────────────────────────────╯
 📋 It is in your clipboard already: just paste it into a message.

 🔁 If that line does not connect: paste here the line from the page ( rd1o.… ), then Enter
```

1. **O usuário remoto** envia este código a você. O programa já o colocou na área de transferência, com o token nele.
2. **Você** pressiona **2** na página, porque este é um código da opção ②, e cola o código ali. A página conecta.

Daqui em diante, tudo é como na opção ②. Não use **4** para este código: em **4**, o campo da resposta só aparece depois que a
página gera o próprio código.

O roteador mantém a porta por uma hora, e enquanto o programa roda, ele pede a porta de novo a cada meia hora:

- Quando você fecha o programa (com **Ctrl+C** ou pela janela dele), o programa fecha a porta.
- Quando o programa para sem fechar a porta, o roteador libera a porta em menos de uma hora.
- Um roteador que só mantém portas permanentemente mantém a porta até o roteador reiniciar.
- Quando o roteador dá outra porta depois de reiniciar, o programa imprime o novo código.

✅ Quando o Windows perguntar se o `adhoc-remotedesk` pode receber conexões, o usuário remoto permite, também para as redes públicas.

✅ Um roteador que não responde está com o UPnP desativado. A página web dele (em geral `http://192.168.1.1`) tem uma chave para o
UPnP, muitas vezes em Avançado ou NAT. Ou use os dois códigos, que não precisam do UPnP.

❌ A partir da mesma rede, o código da internet pode não conectar, porque muitos roteadores não devolvem para dentro os pacotes
dirigidos ao próprio endereço. Na opção ④, o programa não imprime nenhum código para esta rede, mas espera também pela opção ①.
Então, na mesma rede, pressione **1** na página. Depois cole o código da internet com duas mudanças: o endereço do computador
remoto nessa rede e a porta 8765. Mantenha a parte depois de `/` como está, por exemplo
`192.168.1.20:8765/K7QM2XHP9RTA4WZD8CNE-24NDRCK9`. A [opção ①](#way-1) mostra como encontrar esse endereço.

Quando o roteador não abre nenhuma porta, ou o endereço dele não é público (há um NAT do provedor antes dele), use os dois códigos.

<a id="way-4-two"></a>

#### Dois códigos: a página e o programa se encontram por WebRTC

A página e o programa se encontram por WebRTC, como uma chamada de vídeo em um navegador. O navegador tem o WebRTC embutido, e o
programa tem o dele. Os dois perguntam a servidores STUN públicos e gratuitos o endereço em que a internet os vê. Um servidor
STUN diz a um computador apenas esse endereço. A tela e a entrada vão diretamente entre a página e o programa.

Você e o usuário remoto trocam à mão dois códigos curtos, por qualquer mensageiro:

- O código da página, `rd1o.…`, vai de você para o usuário remoto.
- A resposta do programa, `rd1a.…`, volta para você, com o token nela.

1. **O usuário remoto** inicia `adhoc-remotedesk` e pressiona **4**. O programa consulta os 11 servidores STUN dele e espera o
   código da página. Quando o roteador não abriu nenhuma porta, o programa mostra isto:

   ```text
    📥 Paste here the line from the page ( rd1o.… ), then Enter
    💡 On the page: 4, then Make the line - it goes into the clipboard there
   ```

2. **Você** pressiona **4** na página e depois **Gerar o código** na seta ①. O navegador consulta os quatro servidores STUN da
   página para saber o endereço do seu dispositivo. Na imagem, cada servidor recebe ✓, ou fica esmaecido com ✕.
3. **Você** envia o código da página, `rd1o.…`, ao usuário remoto, por chat ou e-mail. A página já colocou o código na área de
   transferência. Se o navegador não deixa a página acessar a área de transferência, pressione **Colocar na área de transferência**.

   Então a página mostra quais servidores STUN responderam, o seu código a caminho do usuário remoto e a espera pela resposta:

   ![Opção 4 na página: os servidores STUN responderam, a página enviou o código dela e espera pela resposta](../page-4-waiting.svg)

4. **O usuário remoto** cola o seu código na janela do programa e pressiona **Enter**. O programa consulta os servidores STUN que
   responderam quando ele iniciou. Depois imprime a resposta dele, `rd1a.…`, com o token nela, e a coloca na área de
   transferência.

   Daí em diante, o programa envia um pequeno pacote aos endereços da página a cada segundo. Como resultado, o NAT do computador
   remoto se abre para esses endereços e deixa a página entrar.
5. **O usuário remoto** envia a resposta de volta a você, a partir da área de transferência, em uma mensagem privada. Faça isso em
   até 15 minutos, porque o programa espera a página por esse tempo.
6. **Você** cola a resposta na seta ②, na mesma página. A página conecta e espera um minuto pelo encontro. Uma página recarregada
   esquece a qual código a resposta pertence.
7. **A página e o programa** se encontram. Depois a página verifica a chave, envia o token e mostra a tela (veja
   [Quando você conecta](#when-you-connect)).

   Para se encontrar, o ICE tenta os endereços dos dois códigos, par por par, e acha um caminho pelos dois NATs. O DTLS
   criptografa esse caminho, e um canal de dados se abre.

A janela do programa mostra a resposta e depois o encontro:

```text
 ✅ The answer is ready
 📨 Send this line to whoever connects:
    ╭───────────────────╮
    │  rd1a.ERBmeVBk…   │
    ╰───────────────────╯
 📋 It is in your clipboard already: just paste it into a message.

 🤝 Met the page: straight, through both routers
```

Na página, a conexão está ativa. A página e o programa se encontraram diretamente, pelos dois roteadores, e o computador remoto
deixou você entrar:

![Opção 4 na página: a página e o programa se encontraram diretamente pelos dois roteadores, e a conexão está ativa](../page-4-alive.svg)

Cada par de códigos atende uma conexão. Um segundo visualizador, ou o mesmo visualizador depois que a conexão cai, gera um novo
código na página e o envia. O programa lê códigos na janela dele enquanto roda, e cada código recebe a própria resposta e o
próprio encontro.

Uma perda curta da rede não encerra a sessão, por exemplo uma troca de Wi-Fi para dados móveis. O programa espera a página por até
20 segundos, e a página espera o programa por 15 segundos. Quando o programa ouve a página de novo, a partir do novo endereço, a
sessão continua. O canal de dados é ajustado para conexões longas: ele mantém mais dados em trânsito antes que a página os
confirme.

Os dois códigos funcionam também em uma mesma rede, porque a resposta carrega o endereço do computador remoto nessa rede. Mas a
opção ① é mais simples ali. Com `--direct`, o programa também espera em `--listen` pelas opções ① e ② o tempo todo. Ele imprime os
códigos delas quando o roteador dele abriu uma porta.

✅ O usuário remoto envia a resposta em uma mensagem privada, porque a resposta carrega o token.

❌ Um celular em uma rede móvel não consegue se encontrar diretamente com um roteador que só deixa entrar o que ele pediu. A rede
do celular dá ao celular uma nova porta para cada endereço. O roteador descarta pacotes de uma porta para a qual ele não escreveu.

❌ Dois NATs simétricos também não conseguem se encontrar diretamente.

A página e o programa sabem dos dois lados antes de tentar se encontrar:

- A página informa sobre a rede dela quando gera o código.
- O programa informa sobre o roteador dele quando inicia. Servidores STUN que respondem de outro endereço deles mostram isso.
- Depois que você cola a resposta, a página diz na hora que a página e o programa não vão se encontrar.

Nesses casos, use a opção ③.

<details>
<summary>O que os dois códigos carregam</summary>

| Código | Gerado por | O que há nele | Tamanho |
|:--|:--|:--|:--|
| `rd1o.…` | A página, quando você pressiona **Gerar o código** | Os endereços em que os servidores STUN viram o seu dispositivo<br>O nome e a senha da página para este encontro<br>A impressão digital do certificado da página | Cerca de 110 caracteres |
| `rd1a.…` | O programa, quando o usuário remoto cola o código da página | O mesmo para o programa<br>O endereço do programa na própria rede dele, e o endereço IPv6 público dele quando tem um<br>O token | Cerca de 160 caracteres |

Cada endereço acrescenta cerca de 10 caracteres.

O código da página não carrega o endereço do seu dispositivo na própria rede dele, porque o navegador oculta esse endereço. Cada
código contém até alguns endereços. Os servidores STUN podem ver um computador em vários endereços quando o tráfego dele sai por
vários caminhos (por exemplo, uma VPN para alguns sites). A página e o programa tentam cada endereço.

</details>

<details>
<summary>Os servidores STUN</summary>

Nem todo servidor STUN é alcançado de todo lugar. O Google é bloqueado na China continental, e um servidor na China pode ser lento
no exterior ou não estar disponível. Por isso, a página e o programa consultam cada um vários servidores e continuam com os que
respondem:

| Onde | O programa consulta | A página consulta |
|:--|:--|:--|
| No mundo todo | Google, Cloudflare, Twilio, Nextcloud, sipgate | Google, Cloudflare |
| China continental | Xiaomi, Bilibili, Mango TV, Douyu, Tencent | Xiaomi |
| Hong Kong | Amazon (região ap-east-1) | Amazon (região ap-east-1) |

- O programa consulta todos os 11 servidores dele ao iniciar e guarda os que respondem, os mais próximos primeiro. A cada encontro,
  ele consulta de novo apenas esses servidores. O endereço em que a internet o vê depende do socket, e cada encontro tem o próprio socket.
- A página consulta os quatro servidores dela ao mesmo tempo toda vez que você pressiona **Gerar o código**, e espera por eles no
  máximo 4 segundos. A página tem menos servidores porque, a partir de cinco servidores, um navegador deixa a busca mais lenta.

</details>

<a id="way-4-datagrams"></a>

#### O canal de datagramas: ponteiro e som

Quando a sessão usa o caminho direto, a página e o programa abrem um segundo canal de dados. Esse canal leva datagramas. Um
datagrama é um pacote solto que a rede não envia de novo se ele se perde. O canal usa a mesma conexão da sessão, então não abre
nenhuma porta.

**Onde funciona**

- Funciona na opção ④, e na opção ③ depois que a sessão passa para o caminho direto.
- Não funciona pelo relay, nem na opção ① nem na opção ②. Ali, todos os dados vão pelo fluxo.
- O navegador da página precisa aceitar canais de dados WebRTC. A página e o programa precisam ser da mesma versão.

**O que ele leva.** O canal leva só dados que um valor posterior substitui:

- a posição do seu ponteiro, da página para o computador remoto,
- a posição do ponteiro do computador remoto, do computador remoto para a página,
- o som do computador remoto, do computador remoto para a página,
- o seu microfone, da página para o computador remoto.

Todo o resto fica no fluxo: os botões e a roda do mouse, as teclas, o texto, a entrada por toque, o vídeo, a área de transferência
e os arquivos. A qualidade do vídeo não muda. O registro da atividade de arquivos não muda.

**Como ajuda.** Em um link que perde pacotes, um pacote perdido atrasa, no fluxo, todos os dados que vêm depois dele. No canal de
datagramas, um pacote perdido não atrasa nada. O ponteiro e o som continuam atuais. Quando um pacote de som se perde, a página e o
programa refazem o som desse pacote, então o som não estala. Em um link que não perde pacotes, o canal quase não muda nada.

**Segurança**

- O canal fica dentro da mesma conexão criptografada do fluxo. Antes de o canal abrir, o caminho direto verifica a chave de cada
  lado.
- O programa aceita datagramas só do visualizador que entrou com o token.
- O programa aceita o ponteiro e o microfone só do visualizador que controla o computador. `--deny input` e `--deny microphone`
  valem para os datagramas como valem para o fluxo.
- O programa limita o número e o tamanho dos datagramas de um visualizador. Ele descarta os datagramas acima do limite, e o fluxo
  não é afetado.
- O programa descarta um datagrama que não é válido, e a sessão continua.

**Quando o canal não está aberto.** A sessão sempre funciona pelo fluxo, e o canal é um acréscimo. Quando o canal não está aberto,
fecha, ou o outro lado não o aceita, o ponteiro e o som vão pelo fluxo. Você não vê nenhum erro.

**O que você vê.** A linha de estatísticas da tela, na página, termina com `ponteiro e som: datagramas` ou
`ponteiro e som: fluxo`. A linha mostra isso só quando a sessão usa o caminho direto. A janela do programa mostra uma linha quando
o canal abre e uma linha quando ele fecha:

```text
 📡 O ponteiro e o som agora vão como datagramas, fora do fluxo: um pacote perdido já não os segura
 📡 O canal de datagramas foi fechado ( 1200 enviados, 1196 recebidos, 4 descartados ): o ponteiro e o som voltam a ir pelo fluxo
```

**Ajustes e custo.** Nenhum ajuste é necessário, e o canal não precisa de nenhuma porta. O canal inicia sozinho. Quando o ponteiro
não se move e nenhum som toca, o canal não usa CPU nem rede, e não tem nenhum temporizador. Para o ponteiro e o som juntos, ele
usa menos de 30 KB por segundo, e nada da largura de banda do fluxo.

<a id="when-you-connect"></a>

## Quando você conecta

Os mesmos passos acontecem em toda opção. A imagem os mostra em ordem: a conexão se torna criptografada, o computador remoto
prova a chave dele, a página envia o token e a tela chega:

![Quando você conecta: a conexão se torna criptografada, o computador remoto prova a chave dele, a página envia o token e a tela chega](../connect.svg)

O código carrega uma verificação da chave do computador remoto. A verificação são os 8 caracteres depois do token e do `-`, e
esses caracteres são os primeiros 40 bits do SHA-256 da chave.

No handshake, o computador remoto prova a chave dele, e a página compara essa chave com a verificação antes de enviar o token.
Se outro computador responde nesse endereço, a chave dele não confere, e ele não recebe o token. Então a página diz
`Não é o computador do código`, e a imagem mostra isso no computador remoto.

Você não compara nada à mão. O código é a prova, porque o usuário remoto o enviou a você.

Se você digita à mão um código sem a verificação, a página guarda a chave que viu primeiro nesse endereço. Depois, a página recusa
outra chave nesse endereço. Se o computador remoto recebeu uma nova chave de propósito (um novo `host.key`), pressione
**Esquecer a chave deste computador** uma vez. Um código com a verificação não precisa desse passo, porque o código informa a nova chave.

<a id="your-computers"></a>

## Seus computadores

A página guarda os computadores a que você se conectou, cada um com um nome que você dá a ele, como **Notebook da mãe** ou
**Escritório**. A lista fica no alto da página, acima das quatro opções. Pressione um nome para conectar: a página usa a opção e o
código próprios desse computador.

| O quê | Como |
|:--|:--|
| Adicionar um computador | Pressione **📷 Escanear** no campo do código e aponte o celular para o QR code na janela do programa.<br>A página pergunta **Que computador é este?**. Digite um novo nome ou pressione um nome que você já tem.<br>Quando o código tem um endereço que já está na lista, a página oferece o nome desse endereço |
| Dar a ele o novo código | O código muda depois de um [novo token](#new-token) e a cada início na opção ③ com uma porta dinâmica.<br>Pressione **📷 Atualizar** no computador e leia o QR code de novo: o mesmo nome recebe o novo código.<br>Ou escaneie com **📷 Escanear** e pressione o nome do computador |
| Ver o código dele | **Código** mostra o código sob o nome e o oculta de novo |
| Levar para o seu computador | Pressione **Copiar**, ou **Enviar** em um celular (para um mensageiro ou e-mail).<br>No seu computador, cole o código na página de lá |
| Acordá-lo | **⏰ Acordar**: outro computador da rede dele, conectado e controlado agora por esta página, envia a ele o sinal do Wake-on-LAN.<br>O botão aparece para um computador que informou a placa de rede dele quando você se conectou |
| Dar a ele outro nome | ✎ |
| Esquecê-lo | ✕ |

✅ Para acordar um computador, ative o Wake-on-LAN para a placa de rede dele em dois lugares. Um é o BIOS ou UEFI dele. O outro é o
driver da placa no Windows: **Gerenciamento de Energia**, **Permitir que este dispositivo ative o computador**. Um computador em
um cabo acorda com mais segurança do que um no Wi-Fi.

A página também guarda um código que você cola à mão, depois que o computador remoto deixa você entrar. A página o guarda com o
nome que o computador remoto informa, e ✎ dá a ele o seu nome. A resposta `rd1a.…` da opção ④ vale para um único encontro. Quando
você escaneia a resposta, ela vai para o campo dela e conecta, mas a página não a guarda.

A página guarda 20 computadores, o último usado primeiro, no navegador em que você abre a página. Outro navegador ou outro
dispositivo tem a própria lista.

**📷 Escanear** mostra a câmera na página quando o navegador permite:

- Uma página aberta a partir de Downloads de um celular não recebe a câmera. Então **📷 Escanear** abre o app de câmera do
  celular. Você tira uma foto do código, e a página lê o código na foto.
- Em um computador sem câmera, **📷 Escanear** pede uma imagem, como uma captura da janela do programa.

O leitor de códigos do próprio navegador lê o código quando o navegador tem um (Chrome no Android). Se não, a página lê o código
por conta própria.

### O idioma da página

A página fala dez idiomas: inglês (English), chinês simplificado (简体中文), chinês tradicional (繁體中文), japonês (日本語),
coreano (한국어), alemão (Deutsch), francês (Français), espanhol (Español), português (Português) e italiano (Italiano). Ela usa o
idioma do seu navegador. Quando o idioma do navegador não é um destes, a página fala inglês. Os mesmos dez idiomas são usados neste
guia: veja a lista de idiomas no alto.

Para mudar o idioma, use a lista no canto superior direito da página. Em uma sessão, pressione ⋯ na barra: a lista fica
no fim do menu ⋯. A página guarda a sua escolha no navegador. A página inicial muda na hora. Um computador que já está aberto
muda de idioma quando você se conecta a ele de novo.

A página não traduz o que vem do computador remoto: os nomes de arquivos e pastas, o nome do computador e as mensagens do
navegador. A imagem do console do programa no diagrama continua em inglês.

### O idioma do programa

O programa e o app para Android falam os mesmos dez idiomas da página. O programa usa o idioma do sistema. O app usa o idioma do
celular, ou o idioma que você escolhe para o app nas configurações do Android. Quando o idioma do sistema não é um dos dez, o
programa fala inglês.

Para mudar o idioma do programa, pressione **6** na primeira pergunta e escolha um idioma na lista. O programa guarda a sua
escolha em `adhoc-remotedesk.settings`. Em um console ou um script, use `--lang <code>` (veja [Opções do programa](#program-options)).
As linhas da [atividade de arquivos](#file-activity) continuam em inglês em todos os idiomas, porque outros programas podem lê-las.

<a id="in-a-session"></a>

## Em uma sessão

Durante uma sessão, a barra da página fica sobre o alto da tela do computador remoto. Para ocultar a barra e ficar com a tela
inteira, puxe a barra para cima pela alça dela, ou pressione a alça. A alça é a aba curta com três linhas sob a barra. Puxe ou
pressione a alça de novo para trazer a barra de volta. A página lembra onde você deixou a barra.

Na esquerda da barra, você vê:

- um ponto: verde quando você controla, azul quando você assiste, amarelo quando a página conecta de novo
- um ponto pequeno para o link de vídeo: verde (**Link de vídeo: bom**), âmbar (**Link de vídeo: lento**) ou vermelho (**Link de vídeo: fraco**).
  Passe o mouse sobre ele para ler as palavras
- o nome do computador
- o caminho da sessão: **Direta**, ou **Pelo relay** na opção ③ até a página e o programa se encontrarem diretamente
- quem assiste e quem controla
- **Assumir controle**, quando você só assiste

Na direita ficam os botões, cada um com um ícone. Passe o mouse sobre um botão para ver uma dica com o que o botão faz:

| Botão | O que faz |
|:--|:--|
| ◁ ○ □ | Somente em um celular: os botões Voltar, Início e Apps recentes do celular |
| ⌨ | Somente em um dispositivo com tela de toque: mostra ou oculta o teclado na tela.<br>Um toque na tela não abre o teclado |
| ✏️ | O seu mouse ou dedo desenha sobre a tela do computador remoto e não o controla (veja [Desenhar sobre a tela](#drawing-over-the-screen)).<br>Enquanto o desenho está ativado, ➚ desenha setas, e o botão redondo muda a cor |
| 🔊 | Liga ou desliga, no seu dispositivo, o som do computador remoto.<br>Desligado quando você se conecta |
| 🎤 | Reproduz o seu microfone nos alto-falantes do computador remoto.<br>Desligado quando você se conecta |
| ⬆ | Envia arquivos do seu dispositivo para a pasta Downloads do computador remoto.<br>Você também pode soltar arquivos e pastas na tela (veja [Arquivos por arrastar e soltar](#files-by-drag-and-drop)) |
| ⬇ | O usuário remoto escolhe um arquivo, e a página o salva no seu dispositivo.<br>Com uma pasta de recebimento (veja abaixo), a página o grava lá |
| 📁 | Abre o painel de arquivos: os discos e as pastas do computador remoto (veja [O painel de arquivos](#the-file-panel)).<br>Só o visualizador que controla o vê, e só quando o usuário remoto ativa **Browse** |
| **Tudo / 1:1 / %** | Como a tela remota se ajusta à sua janela: a tela inteira, 1:1 ou o seu zoom em porcentagem.<br>Veja a lista sob esta tabela |
| ⛶ | Tela inteira.<br>**Alt+Tab**, a tecla Windows e outras teclas do sistema também vão para o computador remoto |
| ⋯ | O botão com três pontos. Ele abre o menu das configurações que você muda só de vez em quando (veja abaixo) |
| Plugue vermelho | Desconecta |

O botão **Tudo / 1:1 / %** e a visualização:

- **Tudo**: a tela do computador remoto cabe na sua janela.
- **1:1**: um pixel da tela remota é um pixel da sua tela, e o texto tem o mesmo tamanho que no computador remoto. Use esta
  visualização para ver uma tela grande a partir de uma pequena. Mova o ponteiro ou um dedo até a borda da janela, e a
  visualização se move nessa direção.
- **%**: o seu zoom. Afaste ou aproxime dois dedos para dar zoom na visualização em torno do ponto entre eles, como no AnyDesk. O
  botão então mostra o zoom em porcentagem.
- Dois dedos que se movem juntos movem uma visualização com zoom ou uma visualização 1:1. Quando a tela inteira está à vista,
  eles rolam a tela no computador remoto.
- Em um trackpad, um gesto de pinça dá zoom na visualização, como dois dedos.
- Pressione o botão para alternar entre **Tudo** e **1:1**. Quando você o pressiona depois de um zoom, você vê a tela inteira de novo.
- Quando a densidade de pixels da sua janela muda (o zoom do navegador, ou a janela vai para outra tela), a visualização 1:1
  e **Ajuste** a acompanham.
- A página guarda Tudo e 1:1 para a próxima vez.

O menu ⋯:

| Item | O que faz |
|:--|:--|
| Os números no alto | O tamanho do quadro, os quadros por segundo, a velocidade da rede e quanto tempo levam a captura, a codificação e a decodificação |
| A lista de monitores | Mostra outro monitor do computador remoto.<br>O monitor em que o usuário remoto trabalha é marcado |
| **Ajuste** | A resolução do computador remoto acompanha o tamanho da sua janela.<br>Quando você a desliga ou sai, a resolução volta ao que era |
| **Auto · 60 fps** | Define o máximo de quadros por segundo que o computador remoto envia.<br>Cada toque a altera: **30 fps**, depois **60 fps**, depois **Auto** de novo.<br>**Auto** acompanha a taxa de atualização da sua tela, até 120.<br>Mais quadros são mais fluidos, mas usam mais da rede e do computador remoto.<br>A página lembra a escolha |
| **Dados: auto** | Define o máximo que o vídeo pode usar da sua rede.<br>Cada toque a altera: **Dados: até 8 Mbit/s**, depois 4, 2 e 1 Mbit/s, depois **Dados: auto** de novo.<br>Em **auto**, o programa acompanha sozinho a velocidade da sua rede.<br>A página lembra a escolha |
| **Pegar seleção** | Leva os arquivos selecionados em um gerenciador de arquivos do computador remoto, como o Explorer. Selecione-os lá primeiro.<br>O ponto é onde o seu ponteiro esteve por último sobre a tela. Os arquivos chegam como os arquivos que o usuário remoto copiou: veja **Salvar aqui** abaixo.<br>Quando nada está selecionado lá, a barra diz **Nada está selecionado no computador remoto**.<br>Só o visualizador que controla vê este item |
| **Capturar arquivos** | Permite que o usuário remoto envie arquivos para você por arrastar e soltar. Uma pequena caixa aparece no canto inferior direito da tela do computador remoto. O usuário remoto arrasta arquivos de uma janela para a caixa, e eles chegam ao seu dispositivo. A caixa fica para mais arquivos até você pressionar o item de novo: ele então diz **Parar captura**.<br>A caixa funciona quando o programa roda na sessão do usuário que está sentado lá. Só o visualizador que controla vê este item, e só quando o usuário remoto deixa passar arquivos e a área de transferência |
| **Pasta de recebimento: nenhuma** | Escolhe uma pasta do seu dispositivo para os arquivos que o computador remoto envia. O item então mostra o nome da pasta depois de **Pasta de recebimento:** (veja [Arquivos por arrastar e soltar](#files-by-drag-and-drop)).<br>**Não usar a pasta de recebimento** esquece a pasta. Somente no Chrome e no Edge em um computador |
| **Trocar Ctrl e Cmd** | Somente em um Mac. Cmd envia Ctrl ao computador remoto, e Ctrl envia a tecla Windows. Use com um computador remoto Windows ou Linux, para que Cmd+C copie lá.<br>A página lembra a escolha |
| **Travar ponteiro** | O seu mouse move o ponteiro do computador remoto sem limites, para jogos e 3D.<br>**Esc** libera o ponteiro |
| **Pedir direitos de admin** | No Windows, o usuário remoto é solicitado a confirmar.<br>Depois você também pode trabalhar em programas que rodam como administrador |
| **Ctrl+Alt+Del** | Envia Ctrl+Alt+Del: o teclado do seu dispositivo não consegue, porque o próprio sistema dele a captura.<br>No Windows funciona quando o programa roda como serviço ([Iniciar com o Windows](#start-with-windows)) |
| **Privacidade: desligada / ligada** | Windows: a tela do computador remoto fica preta para quem está sentado lá, e o mouse e o teclado dele não fazem nada. Você continua vendo e controlando.<br>Ela se desliga quando você sai ou outro visualizador assume o controle |
| **Reiniciar o computador** | O computador remoto reinicia depois que você confirma. O trabalho não salvo nos programas dele é perdido.<br>Quando o programa roda como serviço, a página espera até 10 minutos e conecta de novo |

O menu oferece apenas o que o usuário remoto deixa os visualizadores fazerem ([Configurações do programa](#settings-of-the-program)).

**O codec.** O computador remoto envia vídeo H.265 quando o hardware gráfico dele codifica H.265 e o seu navegador o decodifica.
Senão, envia H.264. Você não escolhe: o programa e a página combinam sozinhos. Quando vários visualizadores assistem a um mesmo
monitor, todos recebem o codec que todos eles decodificam.

Em uma tela estreita, como a de um celular, a barra não tem espaço para os botões de arquivos e o botão de tela inteira. Esses
botões também estão no menu ⋯, e o nome do computador está na dica do ponto.

Também:

- **Teclado.** O layout de teclado do computador remoto vale, como se o seu teclado estivesse ligado ao computador remoto.
- **Área de transferência.** Texto e imagens copiados vão nos dois sentidos. Uma imagem vai como PNG, até 16 MB. Copie uma imagem
  no seu dispositivo e pressione **Ctrl+V** na página. A imagem vai para a área de transferência do computador remoto e é colada
  onde está o foco lá. O navegador pede uma vez a permissão para ler a área de transferência.
- **Arquivos pela área de transferência, para o computador remoto.** Copie arquivos ou pastas no gerenciador de arquivos do seu
  dispositivo e pressione **Ctrl+V** na página. Eles vão para a área de transferência do computador remoto. Então a colagem os
  coloca onde está o foco lá, como uma pasta no Explorer ou uma mensagem em um mensageiro.
- **Arquivos pela área de transferência, a partir do computador remoto.** Quando o usuário remoto copia arquivos lá, a barra diz
  quantos são e mostra **Salvar aqui**. Com uma pasta de recebimento, os arquivos vão para lá na hora. Sem uma, pressione
  **Salvar aqui** e escolha uma pasta: os arquivos vão para lá, com as pastas deles. Um navegador que não consegue gravar em uma
  pasta os baixa um a um. Um nome que já está em uso recebe um número, como na pasta de recebimento: um arquivo salvo nunca substitui outro.
- **Toque.** Até dez dedos no Windows e no Linux com Wayland.
- **Reconexão.** Quando a conexão cai, a página tenta de novo 10 vezes. A primeira tentativa vem após 0,4 segundo, e as
  seguintes vêm com intervalos de 2, 4, 8, 16 e depois 30 segundos. Quando a rede volta, a página tenta na hora. Enquanto a aba
  está oculta, a página não tenta: ela tenta quando você mostra a aba. Depois de uma reinicialização que você pediu, ela tenta a
  cada 10 segundos por 10 minutos.
- **Aba oculta.** Enquanto a página está em uma aba em segundo plano ou em uma janela minimizada, o computador remoto não envia
  vídeo e não gasta nada com ele. A imagem volta quando você retorna.
- **Rede lenta.** A imagem fica mais grosseira em vez de atrasar. O computador remoto reduz a qualidade quando a rede fica para
  trás e a aumenta de novo quando a rede acompanha. Quando um visualizador que está sozinho deixa de confirmar as imagens por um
  tempo, o programa descarta as imagens que esperam e envia uma nova imagem inteira.
- **Rede fraca.** Quando o link de vídeo continua fraco por alguns segundos, a barra diz `A rede parece fraca: a imagem pode
  travar.` uma vez em uma sessão. Um botão ao lado, como **Limitar os dados a 4 Mbit/s**, define o limite de dados um degrau
  abaixo (veja **Dados** no menu ⋯).
- **Uma imagem congelada.** A página vigia o decodificador de vídeo do seu navegador. Quando o decodificador congela ou falha, a
  página cria um novo. Quando ele falha de novo e de novo, a página conecta outra vez e avisa você na barra. Quando o H.265
  falha, a página conecta outra vez, pede somente H.264 e avisa você na barra. Ela mantém essa escolha para aquele computador
  até você fechar a aba.
- **Tela ligada.** Enquanto uma sessão está ativa e você vê a página, a tela do seu dispositivo fica ligada. A página pede isso
  ao navegador, seja qual for a configuração de bateria do celular.
- **Teclado do Mac.** Uma tecla que você pressiona com **Cmd** é solta com **Cmd**, então nenhuma tecla fica pressionada no
  computador remoto.

<a id="files-by-drag-and-drop"></a>

### Arquivos por arrastar e soltar

**Para o computador remoto.** Arraste arquivos e pastas do seu gerenciador de arquivos e solte-os na tela. Uma pasta vai com todos
os arquivos e pastas dela, até 100 000 arquivos em uma única soltura. O primeiro arquivo de uma soltura tem qualquer tamanho. Um arquivo seguinte vai só enquanto
os arquivos da soltura somam 1 TiB ou menos. Quando uma pasta não tem arquivos, nada dela vai. Só o
visualizador que controla pode soltar arquivos, e só quando o usuário remoto deixa os arquivos passarem.

- **O ponteiro segue a sua mão.** Enquanto você arrasta, o ponteiro do computador remoto se move com o seu. Perto do seu ponteiro,
  um rótulo diz para onde os arquivos vão:
  - **Copiar para** e um nome: a pasta da janela do Explorer, ou a área de trabalho, sob o ponteiro.
  - **Copiar para Downloads**: a pasta Downloads do computador remoto.
  - **Copiar para Downloads** e o nome de um programa entre parênteses, depois **não aceita soltar**: há um programa sob o ponteiro, e os arquivos vão para Downloads.
  - Sem rótulo: nada pode ser solto ali.
- **Onde os arquivos ficam.** No Windows, os arquivos vão para a pasta sob o ponteiro quando você os solta. Em todos os outros
  casos, vão para a pasta Downloads. Um arquivo nunca substitui outro arquivo: o novo recebe um nome como `report (2).txt`.

**A partir do computador remoto.** A página salva o que o computador remoto envia de duas maneiras:

- **Com uma pasta de recebimento.** No menu ⋯, pressione **Pasta de recebimento: nenhuma** e escolha uma pasta do seu dispositivo,
  uma única vez. A página guarda a pasta, e o item do menu mostra o nome dela. A página então grava cada arquivo na pasta, pedaço
  por pedaço, e não guarda nenhuma cópia dele na memória, então um arquivo grande não é problema. Uma pasta do computador remoto
  mantém as pastas dela. Um nome que já está em uso recebe um número: `report (2).txt`. Uma transferência que falha ou que você
  cancela não deixa nenhuma parte do arquivo.
  Quando você se conecta de novo, o navegador pode pedir que você permita a gravação na pasta. O item então diz **(pressione para permitir)**.
  A página pergunta no seu primeiro toque ou tecla na página, ou pressione o item.
- **Sem uma pasta de recebimento.** A página reúne o arquivo na memória e o navegador o baixa. **Salvar aqui** pede uma pasta
  a cada vez.

A página aceita um arquivo do computador remoto só se você pediu arquivos: com um botão, no painel de arquivos, com uma colagem ou com
**Capturar arquivos** ligado. Um arquivo que chega sem pedido é descartado. Um arquivo que tem mais bytes do que o computador remoto disse
falha, e os outros arquivos continuam.

A página limpa cada nome que o computador remoto envia antes de gravar o arquivo, com uma pasta de recebimento ou sem ela: remove `\`, `:`,
caracteres de controle, os caracteres que invertem o texto e os caracteres sem largura, encurta um nome para 240 caracteres e recusa `.` e `..`
em um caminho e um caminho com mais de 32 pastas de profundidade.

**Grupos de arquivos.** Os arquivos de uma soltura, uma colagem ou uma pasta vão como um grupo. Eles vão um depois do outro, e a
página não espera a resposta de cada arquivo. Até 64 arquivos e 64 MiB esperam por uma resposta ao mesmo tempo. O computador
remoto responde na ordem dos arquivos. Um arquivo que falha falha só ele, e os outros arquivos continuam.

Enquanto um grupo vai, a linha na barra diz **Arquivo 3 de 12** com o nome e a porcentagem. Ela também mostra o tamanho do grupo
e o número de arquivos com falha. Depois de 2 segundos, mostra também a velocidade e o tempo que falta. Quando nada se move por
10 segundos, a linha diz isso. No fim, a linha diz, por exemplo, **11 arquivos salvos, 1 com falha:** e dá o nome e o motivo dos
primeiros arquivos com falha (três no máximo). **Cancelar** na barra interrompe o grupo e remove o arquivo pela metade.

Uma transferência não pode começar enquanto outra vai. A página recusa uma soltura então, e a barra diz **Aguarde: um arquivo
está a caminho.** Uma pasta que o computador remoto envia também vem como um grupo. O grupo termina quando o programa diz que
enviou o último arquivo.

<a id="the-file-panel"></a>

### O painel de arquivos

O painel de arquivos é uma gaveta na esquerda da página. Ele mostra os discos e as pastas do computador remoto como um gerenciador
de arquivos faz. Você abre uma pasta ali, e os arquivos que você solta vão exatamente para essa pasta. Nada é adivinhado a partir
do que está sob o ponteiro na tela.

O botão 📁, ou **Arquivos** no menu ⋯, abre o painel. O botão só aparece quando o usuário remoto ativou **Browse**
(veja [Configurações do programa](#settings-of-the-program)), quando os arquivos são permitidos e quando você controla o computador. Pressione o
botão **×** ou **Esc** para fechar o painel. O painel fica aberto ou fechado até a sessão terminar. Em uma página estreita, o painel ocupa toda a largura.
Enquanto o painel tem o foco, as suas teclas vão para o painel e não para o computador remoto. Pressione a tela para enviar teclas ao computador de novo.

- **O primeiro nível.** O painel mostra os atalhos (Desktop, Downloads, Documents, Pictures) e os discos. Um disco mostra o rótulo
  dele e uma barra com o espaço livre e o total.
- **Mover-se.** Pressione um nome uma vez para selecioná-lo e pressione-o duas vezes, ou pressione **Enter**, para abrir uma
  pasta. **Backspace** ou o botão ↑ sobe uma pasta, e ← volta. O caminho acima da lista é uma fileira de nomes: pressione um para ir até lá. Pressione a parte vazia do caminho, ou **Ctrl+L**, para digitar um caminho.
  As teclas de seta, **Home**, **End**, **Page Up** e **Page Down** movem a seleção. Uma letra salta para o próximo nome
  que começa com ela. **Ctrl** e **Shift** selecionam mais de um nome; **Ctrl+A** seleciona todos. ⟳ ou **F5** lê a pasta de novo.
- **Pastas longas.** O painel pede 500 nomes por vez e pede a parte seguinte quando você rola até o fim.
- **Duas exibições.** A chave no canto superior direito do painel escolhe a exibição. **Exibição compacta** mostra um ícone e um nome, em colunas que vão de cima para baixo e depois para a direita, como a exibição Lista do Explorador de Arquivos. **Exibição em tabela** mostra o nome, o tamanho e a data. A página lembra a sua escolha.
- **Arquivos ocultos.** Os arquivos ocultos só aparecem quando **Mostrar arquivos ocultos** está ativado. Ele começa desativado.
- **Links.** Um link, uma junction ou outro reparse point aparece com um ícone próprio. O painel nunca o abre, e o computador
  remoto nunca o segue.
- **Nova pasta.** **Nova pasta** pede um nome e cria a pasta na pasta aberta. Um nome tem uma só parte: não tem `/` nem `\`.
- **Enviar.** Solte arquivos e pastas sobre uma pasta da lista: os arquivos vão para essa pasta. Solte-os na parte vazia da lista: eles vão para a
  pasta aberta. A pasta sob a sua mão tem uma moldura, e um rótulo diz **Copiar para** e o nome dela. **Enviar arquivos** e
  **Enviar pasta** enviam para a pasta aberta. Uma pasta vai com todos os arquivos e pastas dela, como na tela. O primeiro nível não tem
  pasta aberta: solte sobre um disco ou um atalho ali. O painel mostra cada arquivo enquanto ele vai. Quando a transferência termina, a lista é lida de novo.
  Quando o computador remoto não consegue receber os arquivos na pasta, o painel avisa, e nenhum arquivo vai.
- **Baixar.** Selecione arquivos e pastas e pressione **Baixar**, ou pressione um arquivo duas vezes. O computador remoto os envia
  um após o outro, e a página os salva como salva os outros arquivos do computador (veja [Arquivos por arrastar e soltar](#files-by-drag-and-drop)).
  Na primeira vez, a página pede que você escolha uma pasta de recebimento. Uma pasta do computador remoto chega com as pastas dela. Você não pode iniciar outra transferência enquanto os arquivos chegam.
  Um disco e um link não podem ser baixados.
  Você também pode arrastar os nomes selecionados e soltá-los fora da página, na sua área de trabalho ou em uma janela de pasta. Isso faz o mesmo que **Baixar**.
  O navegador só pode pedir a pasta de recebimento logo depois de um toque. Quando ele não pede, a página diz para pressionar **Baixar**.
- **Alterações no computador remoto.** Esta parte só funciona quando o usuário remoto ativou **Browse** e **Change** (`--allow modify`).
  Então aparece uma segunda fileira de botões: **Renomear**, **Excluir**, **Recortar**, **Copiar** e **Colar**. Eles agem sobre os nomes selecionados. O
  painel faz uma alteração por vez e lê a pasta de novo depois de cada uma. A barra mostra o resultado, como **3 itens excluídos**,
  ou **Concluídos: 2, com falha: 1** com o nome do primeiro item que falhou e o motivo. Um disco, um link e um nome com um caractere de
  substituição não podem ser alterados.
  - **Renomear (F2).** O nome vira um campo, com o nome sem a extensão selecionado. **Enter** aceita e **Esc** cancela.
    O painel verifica o novo nome na hora, com as regras do sistema remoto: sem `/` nem `\`, sem caractere de controle, nem `.` nem `..`,
    no máximo 255 caracteres. No Windows há mais regras: nenhum de `<>:"|?*`, sem ponto nem espaço no fim, sem nome de dispositivo como `CON`.
    Um nome que já existe é recusado.
  - **Excluir (Del).** O painel pergunta primeiro, com a contagem e os primeiros nomes. **Cancelar** tem o foco. **Mover para a lixeira** envia os
    itens para a lixeira do usuário remoto, que pode restaurá-los lá. Nada é excluído de vez. Quando a lixeira não consegue receber um item,
    ele fica, e o painel avisa. Um celular não tem lixeira, então o painel diz que os arquivos não podem ser excluídos pela página.
  - **Recortar, Copiar e Colar (Ctrl+X, Ctrl+C, Ctrl+V).** Os nomes ficam guardados na página, não na área de transferência do seu dispositivo nem do
    computador remoto, e são esquecidos quando a sessão termina. Um nome recortado aparece esmaecido. **Colar** coloca os itens na pasta
    aberta, ou na pasta que você selecionou, quando você selecionou só uma pasta. Uma pasta não pode ir para dentro de si mesma.
  - **Arrastar.** Arraste um nome, ou os nomes selecionados, sobre uma pasta da lista ou sobre um nome do caminho para movê-los para lá. Segure
    **Ctrl** para copiar. O destino tem uma moldura, e um rótulo diz **Mover** ou **Copiar**. Isto não é uma soltura de arquivos do seu dispositivo: essa envia.
  - **Limites.** O painel envia até 256 nomes de uma vez. Um nome que já está na pasta de destino nunca é sobrescrito: esse item falha
    com **já existe**. O computador remoto nunca altera alguns lugares, como a raiz de um disco, as pastas do sistema e
    a pasta do próprio programa. O painel diz que esse item é protegido.
- **Quando falha.** O painel diz com palavras: essa pasta não existe, não permitido pelo sistema do computador remoto, não é uma pasta,
  o caminho é recusado, o usuário remoto não permitiu, o computador remoto está ocupado, ou ele não respondeu em 10 segundos.
  **Repetir** pergunta de novo.

Um nome que o computador remoto não conseguiu receber como está - caracteres de controle ou mais de 255 caracteres - aparece com um
caractere de substituição e um traço sobre ele. O painel não faz nada com ele.

<a id="drawing-over-the-screen"></a>

### Desenhar sobre a tela

Para mostrar ao usuário remoto onde tocar ou qual campo preencher, desenhe na tela remota em vez de explicar. Pressione **✏️** na
barra. Enquanto o desenho está ativado, o seu mouse ou dedo desenha, e o computador remoto não recebe nenhuma entrada.

| Você | O usuário remoto vê |
| --- | --- |
| Desenha uma linha | A linha, sobre todas as janelas, enquanto você a desenha |
| Toca ou clica | Um círculo ondulante nesse ponto, que diz "aqui" |
| **➚ Seta** ativada e depois desenha | Uma seta de onde você começou até onde soltou |
| **●** | Muda a cor: vermelho, amarelo, verde, azul |

Cada marca fica por um instante e desaparece sozinha em cerca de 2,5 segundos. As marcas deixam passar o mouse e os toques, então o
usuário remoto continua a trabalhar sob elas. Você vê as marcas na imagem como o usuário remoto as vê. Todo visualizador pode
desenhar, não só o visualizador que controla.

Para dar ao usuário remoto um valor para digitar, use a área de transferência. Copie o valor no seu dispositivo e pressione
**Ctrl+V** na página. Então o usuário remoto cola o valor no campo que a marca mostra.

| Computador remoto | As marcas |
| --- | --- |
| Windows, macOS | Mostradas sobre tudo |
| Linux com X11 | Mostradas quando um compositor está rodando (GNOME, KDE e a maioria dos desktops têm um) |
| Linux com Wayland | Não mostradas: o Wayland não deixa nenhum programa colocar uma janela sobre as outras |
| Android | Mostradas sobre os outros apps depois que o usuário remoto permite **Exibir sobre outros apps** (Display over other apps).<br>O app tem um botão para isso |

### Vários visualizadores

Até 8 dispositivos que têm o token podem estar conectados ao mesmo tempo, e cada dispositivo mostra o monitor que escolheu. Todos os
visualizadores veem a tela, e um visualizador controla:

![Vários visualizadores: todos veem a tela remota, e um deles controla](../viewers.svg)

A barra mostra quantos visualizadores assistem e quem controla. Um visualizador que entra controla na hora, e os outros assistem.
Um visualizador que assiste retoma o controle com **Assumir controle**. O teclado, o mouse, **Ajuste**, o microfone, a área de
transferência e os arquivos só chegam ao computador remoto a partir do visualizador que controla. O computador remoto imprime quem
entra e quem sai.

### Vários computadores ao mesmo tempo

Uma página pode se conectar a vários computadores remotos ao mesmo tempo, cada um na própria aba, e você os organiza como quiser:

| O que você faz | O que acontece |
| --- | --- |
| **+** à direita das abas | O formulário volta. Cole o código de outro computador, e o computador abre na própria aba ao lado dos outros.<br>**← Voltar aos computadores conectados** volta sem conectar |
| Arrastar uma aba até a borda de outro computador | A tela se divide: os dois computadores lado a lado, ou um acima do outro.<br>Arraste mais abas, e elas preenchem a página como um mosaico. Você pode mover as bordas entre elas |
| Arrastar uma aba sobre as abas de outro grupo | A aba entra nesse grupo |
| **▣** | O grupo flutua sobre os outros, em qualquer lugar da página, em qualquer tamanho.<br>Pressione **▣** de novo para colocar o grupo de volta entre os outros |
| **⧉** | O computador abre na própria janela do navegador. Coloque a janela em outro monitor, ou ao lado de outros programas.<br>Quando você fecha a janela, o computador volta como uma aba.<br>Se o navegador bloqueia a janela, ele avisa: permita pop-ups para a página |
| ✕ em uma aba | Desconecta esse computador |

Uma aba mostra o nome do computador dela, com ⟳ enquanto a conexão está perdida e a página conecta de novo.

Só os computadores que você vê enviam as telas deles. Um computador atrás da aba de outro computador, ou sob o formulário, não
captura nem codifica a tela dele, e a conexão dele não carrega vídeo. O computador continua conectado e mostra a tela dele na hora
em que você pressiona a aba dele.

<a id="android"></a>

## Android

### Um celular como computador remoto

O app `AdHocRemoteDesk.apk` da versão publicada é para um celular ou tablet com Android 10 ou posterior. Ele mostra a tela do celular na
mesma página que você usa para um computador.

1. **No celular**, instale `AdHocRemoteDesk.apk`. O Android pede uma vez para permitir apps desta origem.
2. **No celular**, abra o AdHoc RemoteDesk e escolha uma das quatro opções, como em um computador.
3. **No celular**, pressione **Show this screen**.
4. **No celular**, o Android pergunta se deve mostrar a tela. Escolha **a tela inteira** (não um único app) e pressione **Iniciar**.
   O AdHoc RemoteDesk pede ao Android a tela inteira.
5. **No celular**, envie o código para a pessoa que vai conectar. O app coloca o código na área de transferência do celular na hora,
   marcado como sensível: o Android 13 e posteriores não o mostram na prévia da área de transferência. Se nada mais for copiado, o app
   remove o código da área de transferência após 60 segundos. **Share** sob o código o envia a um mensageiro.

Na opção ③ o celular fica pronto para você na hora. Na opção ④ ele espera a resposta da página: cole a resposta no app.
**Details** abre o que o app diz sobre cada passo.

Enquanto o celular mostra a tela, uma notificação avisa. **Stop** na notificação ou no app interrompe a exibição.

O app guarda o token dele, como o programa faz, então o token no código não muda de um início para o seguinte. Para bloquear
os códigos que você deu, pressione **🔑 New token: the lines given before let nobody in** em **Show this screen**. O app mostra o novo código no próximo início.

O que o celular faz nesta versão:

| O quê | Como |
| --- | --- |
| A tela | O hardware do celular a codifica, no tamanho que o codificador aceita.<br>Quando o celular gira, a imagem na página gira também |
| O som | O som que os apps reproduzem, se eles deixam o Android capturá-lo: música, vídeo, jogos.<br>Chamadas, nunca.<br>Para o som, o Android pede a permissão do microfone |
| Seus dedos e o mouse | Toques, deslizamentos, arrastos, um toque longo, dois dedos. O celular os recebe como você os faz, não depois.<br>O botão esquerdo do mouse é um dedo, o botão direito é **Voltar**, o botão do meio é **Início**.<br>A roda rola |
| Os botões do celular | **◁ ○ □** na barra da página: Voltar, Início, Apps recentes.<br>**Esc** também é Voltar |
| Seu teclado | O que você digita vai para o campo em foco no celular, em qualquer idioma, porque a página envia caracteres, não teclas.<br>A partir do Android 13, Enter, Backspace, Delete, as setas, Home e End funcionam no campo.<br>Antes do Android 13, só Enter, Backspace e Delete funcionam (Enter a partir do Android 11) |
| Seu microfone | Pressione **Microfone** na página, e o celular reproduz a sua voz no alto-falante dele.<br>O app mantém o próprio som fora do som que envia, para que a sua voz não volte para você |
| Texto e imagens do computador | **Ctrl+V** na página os cola no campo em foco no celular. Uma imagem entra se o app no celular aceita imagens (um mensageiro aceita).<br>Se o celular não deixa você controlá-lo, eles ficam na área de transferência do celular. Toque em um campo, mantenha pressionado e toque em **Colar** |
| Texto e imagens para o computador | **Ctrl+C** ou **Ctrl+X** na página copia no celular, e a cópia vai para a área de transferência do computador na hora.<br>O usuário remoto também pode enviá-los:<br>• texto selecionado em qualquer app: **To the computer** no menu de seleção<br>• texto ou uma imagem compartilhados com o AdHoc RemoteDesk, também pela galeria<br>• qualquer coisa copiada: **Send the clipboard** na notificação<br>Depois cole-os no computador |
| Arquivos do computador | Vão para a pasta do app: `Android/data/org.unirail.adhoc.remotedesk/files/Download` |
| Arquivos do celular | Pressione **Obter arquivo** na página. O celular mostra o seletor de arquivos dele, o usuário remoto escolhe o arquivo, e a página o salva.<br>Só o visualizador que controla pode pedir. O celular mostra no máximo 2 seletores ao mesmo tempo, para todos os visualizadores juntos |

O Android só deixa um app ler a área de transferência enquanto o app está em primeiro plano. Por isso o celular não envia a área
de transferência dele sozinho: o texto só vai quando alguém o envia.

Para o controle pela página e para as marcas, o usuário remoto precisa permitir duas permissões uma única vez (veja
[O que permitir no celular](#what-to-allow-on-the-phone)). Até lá, o celular só mostra a tela dele, e a barra da página diz
**✋ O celular ainda não permite controle**. A mensagem some assim que o usuário remoto ativa o controle.

Enquanto o AdHoc RemoteDesk mostra a tela, a tela do celular fica acesa, porque o Android interrompe a exibição quando o celular
bloqueia. Se o celular bloquear mesmo assim, ou se alguém interromper a exibição pela barra do sistema, o celular avisa em uma
notificação. Então abra o AdHoc RemoteDesk e mostre a tela de novo.

**Economia de bateria** é uma configuração do app: **Off**, **Auto** ou **On**. O padrão é **Auto**. Quando a economia está ativada, o
celular envia uma imagem menor, no máximo a 30 quadros por segundo, e uma tela que não muda é enviada de novo depois de 1,5 segundo, não
depois de 0,25 segundo. O custo é um pouco mais de atraso quando a tela começa a mudar. **Auto** ativa a economia quando a bateria está em
20% ou menos, ou quando a Economia de Bateria está ativada, e a desativa enquanto o celular carrega. **On** mantém a economia ativada também
enquanto o celular carrega. Abaixo de 10% e sem carregar, o celular envia no máximo 15 quadros por segundo. O app mostra o estado, e o
ícone de folha na barra da página o mostra ao visualizador. Quando a página está oculta, o celular para o codificador e o monitor não o alimenta.

<a id="what-to-allow-on-the-phone"></a>

### O que permitir no celular

O app precisa destas permissões:

| O quê | Para quê | Quando |
| --- | --- | --- |
| Mostrar a tela | A imagem.<br>Na janela do Android, escolha **a tela inteira** (não um único app) e depois **Iniciar** | A cada início, porque o Android pergunta toda vez |
| Microfone, notificações | O som que os apps reproduzem (o Android o concede como a permissão do microfone).<br>A notificação de que a tela está sendo mostrada | Uma vez, no primeiro início |
| Exibir sobre outros apps (Display over other apps) | As marcas que o visualizador desenha | Uma vez. No app, **Allow** ao lado de **Marks over the screen** abre a página do Android. Ative o AdHoc RemoteDesk ali |
| Acessibilidade: **AdHoc RemoteDesk: control from the page** | Toques, deslizamentos, os botões do celular, digitação | Uma vez, com os passos abaixo |
| Acesso a todos os arquivos | As pastas de todo o armazenamento no painel de arquivos da página. Só quando **Files in the page** está ativado | Uma vez. No app, **Allow** ao lado de **All files of the phone** abre a página do Android. Ative o AdHoc RemoteDesk ali |

O app mostra o que ainda não foi permitido em **Finish the setup, once** e oculta essa seção quando tudo está permitido. Alguns
celulares, entre eles os da Xiaomi, desativam o controle quando uma nova versão do app é instalada. Então a linha aparece de novo: ative o
controle como na primeira vez.

O app tem duas chaves para o painel de arquivos da página. As duas começam desativadas.

| Chave | O que o visualizador pode fazer quando ela está ativada |
| --- | --- |
| **Files in the page** | O visualizador que controla o celular vê as pastas dele, leva arquivos dele e coloca arquivos nelas (a opção `--allow browse`). O app então pede **Acesso a todos os arquivos** |
| **Change files in the page** | O visualizador também pode renomear, mover e copiar arquivos e pastas (a opção `--allow modify`). A chave só funciona quando **Files in the page** está ativado. Quando você desativa **Files in the page**, esta chave também se desativa |

O app não pode excluir no celular, porque um celular não tem uma lixeira que um programa possa usar, e o programa só exclui para uma lixeira. Quando o visualizador pede para excluir um arquivo, o celular o mantém e a página diz que o arquivo não pôde ir para a lixeira.

O Android só deixa um app controlar outros apps como um serviço de acessibilidade. Cada fabricante de celular coloca a lista desses
serviços em um lugar diferente. Para ativar o controle, o usuário remoto faz estes passos no celular:

1. No AdHoc RemoteDesk, pressione **Turn on** ao lado de **Control from the page**. O Android abre **Acessibilidade**.
2. Role **Acessibilidade** até o fim, até a lista de serviços de apps instalados. Em um celular Xiaomi, essa lista é
   **Apps baixados** em **Permissões**:

   ![As configurações de Acessibilidade de um celular Xiaomi, com Apps baixados no fim](../android/accessibility.png)

3. Toque em **AdHoc RemoteDesk: control from the page**. Ative **Usar AdHoc RemoteDesk: control from the page** e permita na
   janela que abre. A chave fica então ativada:

   ![O serviço de controle do AdHoc RemoteDesk com a chave ativada](../android/control-on.png)

   Você não precisa da chave de atalho abaixo dela. Essa chave só coloca um botão de acessibilidade na tela.

4. Se a chave estiver cinza e o Android disser que a configuração é restrita, permita primeiro as configurações restritas para o app. O
   Android exige isso para um app instalado a partir de um arquivo. Abra **Configurações → Apps → AdHoc RemoteDesk**, toque em **⋮** no canto superior direito, toque em
   **Permitir configurações restritas** e volte ao passo 1.

Se a lista de serviços não está onde o passo 2 diz, procure-a pelo fabricante do celular:

<details>
<summary>Onde cada fabricante de celular coloca a lista de serviços</summary>

| Celular | A lista de serviços em Acessibilidade |
| --- | --- |
| Xiaomi, Redmi, POCO (HyperOS, MIUI) | Aba **Geral**, no fim: **Permissões → Apps baixados** |
| Google Pixel, Motorola, Nokia: Android como o Google o faz | **Apps baixados** (Android 12 e anteriores: **Serviços instalados**) |
| Samsung (One UI) | **Apps instalados** |
| OnePlus, OPPO, realme (OxygenOS, ColorOS) | **Apps baixados** |
| vivo (OriginOS, Funtouch OS) | **Serviços instalados** |
| Honor, Huawei (MagicOS, EMUI) | **Serviços instalados** |

O caminho da Xiaomi é o caminho do HyperOS no Android 16. Os outros nomes são como cada sistema os mostra, e uma nova versão de um
sistema pode movê-los.

</details>

Se você ainda não encontra uma configuração, use a busca em **Configurações** (a lupa no alto) com estas palavras:

| Para encontrar | As palavras a buscar |
| --- | --- |
| O próprio serviço | AdHoc RemoteDesk |
| A lista de serviços | Apps baixados, Serviços instalados, Apps instalados |
| A chave cinza | Permitir configurações restritas |
| As marcas | Exibir sobre outros apps |

Ou pressione **How on this phone?** sob a linha no app. O navegador do celular então pesquisa na web como fazer isso, com o
fabricante do celular e a versão do Android nas palavras da busca.

<a id="a-phone-as-your-device"></a>

### Um celular como seu dispositivo

A página funciona no Chrome em um celular ou tablet como em um computador. Baixe `AdHocRemoteDesk.html` da versão publicada para o
celular, abra-o no Chrome e cole o código do computador remoto. Então os seus dedos funcionam assim:

| No seu celular | No computador remoto |
|:--|:--|
| Toque, arrasto, um toque longo | Toque no Windows e no Linux com Wayland.<br>O mouse no macOS e no Linux com X11 |
| Toque e, na hora, toque e segure no mesmo lugar | O botão direito do mouse nesse lugar: o menu do que o toque selecionou |
| Dois dedos se movendo juntos | Quando a visualização tem zoom ou está em 1:1, eles movem a visualização no seu celular.<br>Quando a tela inteira está à vista, eles rolam no computador remoto |
| Dois dedos se afastando ou se aproximando | Dão zoom na visualização no seu celular, não no computador remoto |
| Um dedo na borda, quando a visualização está em 1:1 ou com zoom | A visualização se move nessa direção |
| Toque no campo, ⌨ na barra e digite | O teclado do celular aparece e digita o texto onde o computador remoto tem o cursor. ⌨ de novo oculta o teclado.<br>A tela remota sobe com o teclado e mantém o tamanho, então o campo em que você tocou fica acima do teclado.<br>Um toque na tela não abre o teclado |
| ✏️ e depois um dedo | Desenha sobre a tela do computador remoto |
| ⌘ na barra | Mostra, sob a barra, uma fileira das teclas que um celular não tem: Ctrl, Alt, Shift, Win, Ctrl+Alt+Del, Esc, Tab, Del, as setas, Home, End, PgUp, PgDn, F1-F12, PrtSc |

A barra se ajusta à tela estreita. Os arquivos e a tela inteira estão no menu ⋯ dela. A alça da barra oculta a barra, então a tela
remota preenche toda a tela do celular.

Na fileira de teclas, Ctrl, Alt, Shift e Win ficam pressionadas até a próxima tecla. Toque em **Ctrl** e depois em **C** no teclado do celular, e
o computador remoto recebe Ctrl+C. Toque de novo em uma tecla mantida para soltá-la. A fileira rola para o lado para as teclas depois de F1.

<a id="options-of-the-program"></a>
<a id="program-options"></a>

## Opções do programa

Quando você inicia o programa sem opções (com um clique duplo), ele pergunta na janela dele o que precisa. Ele guarda as suas respostas em
`adhoc-remotedesk.settings`, ao lado dele. Com opções, o programa não pergunta nada, então você pode iniciá-lo de um console, um script ou um
serviço.

| Opção | Padrão | O que faz |
|:--|:--|:--|
| `--listen <address:port>` | `0.0.0.0:8765` | Onde o programa espera a página nas opções ① e ② |
| `--token <token>` | a variável `RDP_TOKEN`, senão o token em `adhoc-remotedesk.settings` | O token que a página precisa fornecer.<br>Se `adhoc-remotedesk.settings` não tem um token, o programa cria um e o guarda ali |
| `--key <file>` | `host.key` ao lado do programa | A chave do computador remoto. A página reconhece o computador por essa chave |
| `--software` | | Windows: o processador codifica o vídeo, mesmo quando a placa gráfica pode. O vídeo é então H.264.<br>Uma tela com mais de 4096 pixels de lado é então enviada com metade do tamanho |
| `--gdi` | | Windows: o programa copia a tela com o GDI, não com a duplicação do DXGI, e o processador codifica o vídeo, como com `--software`. Ele faz isso sozinho quando a duplicação não inicia (uma máquina virtual sem placa gráfica, uma sessão remota, um driver sem ela).<br>O GDI é mais lento: uma tela de 4K ou mais dá menos quadros por segundo. A variável `RDP_GDI=1` faz o mesmo |
| `--relay <the line of the relay>` | porta `40000` | Opção ③: o programa se encontra com a página por este relay com o AdHoc Relay.<br>Dê o código do relay entre aspas, como a página do AdHoc Relay no roteador o copia.<br>A forma do código está abaixo da tabela |
| `--relay-password <16 characters>` | a variável `RDP_RELAY_PASSWORD` | A senha ou a chave do relay, quando o código de `--relay` não tem uma |
| `--forward <port>` ou `--forward <address:port>` | | Somente com `--relay`.<br>O relay leva a esta porta do computador remoto, como `3389` (Windows Remote Desktop), ou a um endereço:porta na rede dele. Ele não leva ao AdHoc RemoteDesk.<br>Veja [O relay para outros servidores](#relay) |
| `--direct` | | Opção ④.<br>Primeiro o programa pede ao roteador que abra a porta de `--listen` para este computador, para um único código.<br>Se o roteador não a abre, o programa se encontra com a página por WebRTC, e você cola o código da página na janela do programa.<br>O tempo todo, o programa também espera em `--listen` pelas opções ① e ②.<br>Você não pode usá-lo junto com `--relay` |
| `--deny <what>` | | O que os visualizadores não podem fazer, separado por vírgulas: `input`, `clipboard`, `files`, `sound`, `microphone`, `privacy`, `restart`.<br>Por exemplo, `--deny files,restart` |
| `--allow <what>` | | O que os visualizadores só podem fazer quando você permite, separado por vírgulas. Os nomes são `browse` e `modify`.<br>`browse`: um visualizador que controla o computador pode listar os discos e as pastas dele, criar uma pasta, levar um arquivo ou uma pasta dele e escolher a pasta para os arquivos que envia. Ele precisa de `files`, então `--deny files` o impede.<br>`modify`: o visualizador também pode renomear, mover, copiar e excluir (para a lixeira) o que vê. Ele precisa de `browse`.<br>O programa faz isso com os direitos do usuário no console.<br>Por exemplo, `--allow browse,modify` |
| `--lang <code>` | o idioma que você escolheu no menu, senão o idioma do sistema | O idioma dos textos do programa: `en`, `zh-CN`, `zh-TW`, `ja`, `ko`, `de`, `fr`, `es`, `pt` ou `it`.<br>`--lang auto` usa o idioma do sistema, e não o que você escolheu no menu.<br>O menu faz o mesmo com **6**, e guarda a escolha. As linhas da atividade de arquivos continuam em inglês |
| `--install`, `--uninstall` | | Windows, como administrador: cria o serviço que inicia o programa com o Windows, ou o remove. O serviço usa as configurações de `adhoc-remotedesk.settings` ao lado do programa. O menu faz o mesmo com **5** e depois **8** ([Iniciar com o Windows](#start-with-windows)) |

O código de `--relay`:

- Antes do primeiro 👉 está a senha do relay, ou a chave de uma porta fixa ou de um usuário.
- Depois de `:` está a porta de pedidos do relay, quando não é 40000.
- Você pode omitir o 👉 no final.
- Se o endereço do relay muda, o código tem 🌐 no lugar do primeiro 👉, e o programa lê o endereço do relay:
  - Cada parte entre dois 🌐 é uma chave de leitura, 👉, o relay onde o programa lê o endereço, `:` e a porta desse relay.
  - Depois do último 🌐 está a porta de pedidos do relay por onde você conecta.
- Você pode digitar 👉 como `>` e 🌐 como `@`.

Exemplos:

```text
adhoc-remotedesk --token MySecretToken2026          a token of your own, not the kept one
adhoc-remotedesk --listen 192.168.1.20:9000         only in the local network, on port 9000
adhoc-remotedesk --relay 'Tr7kQ2xZp4Lm9sWd👉router.example.org:20000👉'                      a relay whose port of requests is 20000
adhoc-remotedesk --relay 'Fx2pL8wNq7Rk3mZa👉router.example.org:40000👉'                      the key of a fixed port of it: the same line at every start
adhoc-remotedesk --relay 'Tr7kQ2xZp4Lm9sWd🌐Rk8mP2qLx3Vb7NtY👉198.51.100.9:40000🌐40000👉'  its address changes: read at 198.51.100.9
```

<a id="safety"></a>

## Segurança

**O token**

- Só entra quem tem o token.
- Depois de 5 tokens errados seguidos de um endereço, o computador remoto não deixa esse endereço entrar por um minuto. Um token certo apaga a contagem do endereço
  dele. A contagem de um endereço recomeça após 10 minutos sem um token errado. Um endereço IPv6 conta pelos seus primeiros 64 bits (a rede /64 dele), porque um
  computador pode usar qualquer endereço dessa rede.
- As páginas que encontram o programa por WebRTC (opção ④ com dois códigos, e opção ③ depois que a sessão passa para o caminho direto) vêm do endereço do próprio
  programa, então dividem uma só contagem. O limite de conexões de um endereço não vale para elas.
- Enquanto os tokens errados do último minuto, de todos os endereços juntos, forem 200 ou mais, o computador remoto não deixa ninguém entrar.
- O programa aceita no máximo 64 conexões ao mesmo tempo, 16 delas de um endereço, e 40 conexões novas de um endereço em 10 segundos. Ele fecha uma conexão que não
  fez login após 45 segundos.
- O programa cria o token na primeira inicialização e o guarda, então o código não muda. `--token` dá outro token.
- `adhoc-remotedesk.settings` ao lado do programa guarda o token como texto simples. No Linux e no macOS, o programa cria esse arquivo, e o arquivo da chave, só para
  o dono. Com o serviço no Windows, só o sistema e os administradores podem lê-los. Nos outros casos, qualquer pessoa que consiga ler a pasta do programa pode ler o token.
- Para bloquear todos os códigos dados antes, pressione **5** e depois **9** ([New token](#new-token)).
- Os códigos com o token passam pela área de transferência. Um histórico da área de transferência (no Windows, **Win+V**) ou uma área de
  transferência compartilhada entre dispositivos os guarda. O app do celular marca o código como sensível e o remove após 60 segundos.
- A página guarda [seus computadores](#your-computers) no navegador, com os códigos e tokens deles. Qualquer pessoa que use esse navegador pode
  conectar a eles enquanto o programa de lá roda com o mesmo token.
- ✕ ao lado de um computador na lista faz a página esquecê-lo.

**A chave**

- A página verifica a chave do computador remoto.
- Se uma chave diferente responde em um endereço que a página conhece, a página a recusa, porque outra pessoa pode estar respondendo ali.

**Criptografia**

- Tudo entre o seu dispositivo e o computador remoto é criptografado com o [Noise](https://noiseprotocol.org/).
- Os roteadores no caminho e o relay repassam os dados sem lê-los.

**O relay**

- `adhoc-remotedesk.settings` ao lado do programa guarda a senha do relay como texto simples, à parte do endereço do relay.
- Esse arquivo tem a proteção dita acima para o token: qualquer pessoa que consiga lê-lo pode ler essa senha.
- A senha ou a chave do relay nunca viaja pela rede. O programa indica a senha ou a chave pelo id dela e assina com ela.
- O programa aceita apenas as respostas que a chave assinou.
- O relay dá a porta de encontro apenas ao id do programa: 8 bytes aleatórios, novos a cada início.
- O relay dá uma porta fixa apenas à chave dela.
- Só o endereço de onde o programa enviou o pedido pode abrir a porta de encontro.
- Quem alcança a porta de encontro ainda precisa do token.
- Com `--forward`, o relay leva direto ao servidor indicado. Quem disca para a porta de encontro alcança esse servidor, sem nenhum
  token do AdHoc RemoteDesk.
- O login próprio desse servidor é então a única proteção dele. Veja [O relay para outros servidores](#relay).

> [!WARNING]
> Dê ao servidor por trás de `--forward` um login difícil de adivinhar, porque as pessoas vão tentar adivinhá-lo. Para o Windows Remote
> Desktop, use uma senha longa só dele, de 16 caracteres ou mais.

**Opção ④**

- Com um código, o roteador abre a porta do programa para a internet enquanto o programa roda, como na opção ②.
- Então só entra quem tem o token, e a porta fecha quando o programa para.
- Com dois códigos, a resposta do programa carrega o token, e a resposta vai apenas para a pessoa que enviou o código.
- Os servidores STUN conhecem os endereços dos dois lados e nada mais.
- Os dados vão direto entre os dois lados, criptografados duas vezes: pelo DTLS e pelo Noise dentro dele.

**O celular**

- O app controla o celular apenas enquanto mostra a tela dele, e apenas para o visualizador com o token.
- O serviço de acessibilidade do app não faz mais nada.
- O usuário remoto pode desativar o serviço nas configurações do celular a qualquer momento.
- O app coloca o código, que contém o token, na área de transferência marcado como sensível, e o remove após 60 segundos se ainda estiver lá.
- Só o próprio app pode fazer o celular enviar a área de transferência dele ao computador. Nenhum outro app pode.
- O app mantém o próprio som fora do som que envia, então o microfone da página não volta para a página.

**O que o usuário remoto decide**

- O usuário remoto escolhe o que os visualizadores podem fazer ([Configurações do programa](#settings-of-the-program)). O programa recusa o que
  está desativado, seja o que for que uma página peça.
- A privacidade se desativa sozinha quando o visualizador que a ativou sai ou deixa de controlar.
- O painel de arquivos fica desativado até o usuário remoto permitir (`--allow browse`, ou **0** nas configurações). Então um visualizador que controla
  o computador pode ler e gravar onde o usuário no console pode, e em nenhum outro lugar. Com o serviço, o programa age como
  o usuário que fez login no console. Se ninguém fez login, o painel recusa.
- O painel mostra um link (um link simbólico, uma junction ou outro reparse point) e nunca entra nele. O programa recusa um caminho
  que passa por um link.
- Alterar arquivos fica desativado até o usuário remoto permitir também (`--allow modify`, ou **m** nas configurações). O programa não
  sobrescreve um arquivo: um nome que já existe faz esse item falhar. Ele não altera a raiz de um disco, as pastas do sistema,
  a pasta do programa e os arquivos da chave e das configurações dele. Excluir move o item para a lixeira e nunca o exclui de
  vez. Quando a lixeira não consegue receber o item, o item fica.
- O programa escreve cada uso do painel na janela dele como uma linha com a hora: quem listou o quê, quem levou o quê, quem escolheu uma
  pasta, quem alterou o quê e cada recusa ([File activity](#file-activity)).

**O serviço do Windows**

- O serviço executa o programa como o sistema, então o visualizador alcança a tela de login e os avisos do Windows (UAC). Quem
  tem o código e o token dele entra a qualquer momento, sem ninguém no computador remoto. Mantenha o código privado.
- O serviço guarda uma cópia de `adhoc-remotedesk.settings` na pasta dele. Para mudar o token, pressione **5** e depois **9**, e desative
  e ative o serviço de novo com **8**. O usuário remoto então envia a você o novo código.
- O serviço guarda `host.key`, `adhoc-remotedesk.settings` e o arquivo do código na pasta dele só para o sistema e os administradores. Os outros usuários do
  computador não podem lê-los.
- **Pedir direitos de admin** inicia o programa de novo como administrador. O programa entrega o token e a senha do relay ao novo processo em um arquivo temporário,
  que o novo processo lê e apaga, e não na linha de comando, que outros programas do computador podem ler.
- **Ctrl+Alt+Del** usa a biblioteca `sas.dll` do Windows. O programa a carrega só da pasta `System32`.
- O serviço não mostra nenhuma janela: o usuário remoto não vê nenhuma notícia de quem conecta, nem nenhuma linha da atividade de arquivos. O registro dele é `adhoc-remotedesk-service.log`, em
  `C:\Program Files\AdHoc RemoteDesk`.
- Os arquivos colados a partir da página vão para `C:\ProgramData\AdHoc RemoteDesk\pasted`, onde todo usuário do computador pode lê-los. O
  programa guarda ali as duas últimas colagens e remove as mais antigas.

<a id="when-something-goes-wrong"></a>

## Quando algo dá errado

Se o programa travar no Windows, a janela dele mostra o que deu errado e fica aberta até você pressionar **Enter**. O programa também
escreve o relatório em `adhoc-remotedesk-crash.log` ao lado do programa, ou em `%TEMP%` se não conseguir escrever ao lado de si mesmo. O relatório
mostra:

- o que falhou,
- a biblioteca em que falhou,
- as chamadas que levaram até ali.

Se essa biblioteca não está na pasta do programa, ela pertence ao Windows ou a outro programa, como uma VPN ou um antivírus. Se
ela não pertence ao Windows, desative esse outro programa e inicie o AdHoc RemoteDesk de novo. Se a janela diz que a biblioteca
é um provedor em camadas do Winsock (um LSP), desativar o outro programa não ajuda. Siga os passos que a janela dá.
Ao relatar uma falha, anexe o arquivo de registro.

As tabelas abaixo listam o que você pode ver na página, na janela do programa e em um celular. A página mostra as mensagens dela sob a
imagem, ao lado das partes dela ou na barra.

**Qualquer opção**

| A página diz | Por quê | O que fazer |
|:--|:--|:--|
| `O computador não responde` | O endereço não alcança o computador remoto, ou o programa não está rodando lá | Verifique o endereço e a porta.<br>De outra rede, use a opção ②, ③ ou ④ |
| `Recusado: token incorreto.` | O token não confere | Copie o token de novo.<br>Para a opção ③, copie o código inteiro de novo |
| `Recusado: muitos tokens incorretos` | 5 tokens errados seguidos do seu endereço, ou muitíssimos tokens errados de todos os endereços | Aguarde um minuto |
| `Recusado: o computador já tem o máximo de visualizadores que aceita.` | 8 visualizadores já estão conectados | Aguarde até um visualizador sair |
| `O computador responde com outra chave` | O computador remoto tem um novo arquivo de chave, ou um computador diferente responde nesse endereço | Se a chave mudou de propósito, pressione **Esquecer a chave deste computador** |
| `Isso não é um código do computador remoto: …` | Você colou outra coisa no campo da seta | Cole o código inteiro que o programa imprimiu, por exemplo `192.168.1.20:8765/K7QM2XHP9RTA4WZD8CNE-24NDRCK9` |
| `Falta o token: …` | O campo tem só o endereço, sem `/` e o token | Cole o código inteiro que o programa imprimiu |

**Opção ③**

| O que você vê | Por quê | O que fazer |
|:--|:--|:--|
| A página não entra, e o programa espera | O código é de um início anterior do programa.<br>Ou o computador remoto ficou em suspensão por um minuto ou mais, e o relay já não mantém a porta dele | O usuário remoto inicia o programa de novo e envia o novo código.<br>O usuário remoto desativa a suspensão |
| O programa diz `AdHoc Relay: no port of meeting from …` | Uma senha ou chave errada.<br>Ou uma porta de pedidos errada (um código de porta fixa com uma porta própria nele).<br>Ou o relay bloqueia o endereço do computador remoto depois de chaves erradas | Copie o código do relay de novo da página do AdHoc Relay no roteador, porque a senha ou a porta dele podem mudar.<br>Veja o [AdHoc Relay](https://github.com/AdHoc-Protocol/AdHocRelay#when-something-goes-wrong) |
| Várias reconexões rápidas e depois nenhuma conexão | O AdHoc Relay bloqueia um endereço por 10 minutos depois de 5 conexões com menos de 20 segundos do mesmo endereço e da mesma porta. Várias reconexões rápidas seguidas podem chegar a este limite | Espere 10 minutos.<br>Ou use outra via |

**Opção ④, na página**

| A página diz | Por quê | O que fazer |
|:--|:--|:--|
| `Conexão direta: este dispositivo e o computador remoto não se encontram diretamente` | A rede do seu dispositivo dá a ele uma nova porta para cada endereço, como as redes móveis fazem. O roteador do computador remoto só deixa entrar o que ele pediu.<br>A página descobre isso quando gera o código dela, e o programa descobre ao iniciar, antes do encontro | Use a opção ③.<br>Ou conecte o seu dispositivo ao Wi-Fi.<br>Ou encaminhe uma porta para o computador remoto no roteador dele |
| `Conexão direta: o computador remoto não respondeu a nenhuma verificação` | O roteador do computador remoto, ou um firewall no computador remoto, não deixa entrar nada que o computador remoto não pediu.<br>Acima desta mensagem, o registro mostra cada endereço do computador remoto, as verificações enviadas para lá e as verificações respondidas | Use a opção ③.<br>Ou encaminhe uma porta para o computador remoto no roteador dele |
| `Conexão direta: as verificações do computador remoto chegaram, nenhuma resposta dele chegou` | Algo entre o seu dispositivo e o computador remoto deixa o tráfego passar em uma única direção | Use a opção ③ |
| `Conexão direta: os endereços se encontraram, mas o canal criptografado não abriu` | O programa desistiu deste encontro porque foi interrompido, passaram 15 minutos, ou a resposta é de um código anterior | Pressione **Gerar o código** e envie o novo código |
| `Esta resposta é de um código gerado antes: …` | Uma resposta (`rd1a.…`) chegou, mas esta página não gerou um código, porque alguém recarregou a página depois que ela gerou o código | Pressione **Gerar o código** e envie o novo código |
| `A conexão direta foi perdida: crie uma nova.` | A conexão da opção ④ caiu | Pressione **Gerar o código** e envie o novo código |
| A linha de estatísticas na página termina com `ponteiro e som: fluxo` | O canal de datagramas não está aberto. O navegador não aceita canais de dados WebRTC, ou a página e o programa não são da mesma versão | Use um navegador que aceite canais de dados WebRTC.<br>Use a página que o programa fornece.<br>Nada se perde: a sessão funciona pelo fluxo |

**Opção ④, na janela do programa**

| O que você vê | Por quê | O que fazer |
|:--|:--|:--|
| O programa diz `Not a line of the page` | Outra coisa foi colada na janela do programa | Cole o código inteiro da página, `rd1o.…` |
| O programa diz `None of the 11 public STUN servers answers` ao iniciar, ou `No public STUN server answered` em um encontro | O computador remoto não alcança nenhum servidor STUN. Ele não tem internet, ou um firewall bloqueia o UDP | Então só uma página na mesma rede pode se encontrar com o computador remoto.<br>Use a opção ① ou ③ |
| O programa não mostra nenhum código próprio e pede o código da página na hora | O roteador não fala UPnP, NAT-PMP nem PCP, ou os tem desativados.<br>Ou o roteador está atrás do NAT do provedor (CGNAT) ou atrás de outro roteador | Use [dois códigos](#way-4-two).<br>Ou ative o UPnP nas configurações do roteador.<br>Ou use a opção ③ |
| O programa diz `The router gave another port` | O roteador reiniciou e deu uma nova porta | Envie o novo código que o programa mostra |
| O código da internet não conecta a partir da mesma rede | O roteador não devolve para dentro da rede as conexões dirigidas ao próprio endereço | Nessa rede, pressione **1** na página.<br>Cole o código da internet com o endereço do computador remoto nessa rede e a porta 8765: veja [Um código](#way-4-one) |
| O programa diz `The router of this computer is strict` ao iniciar | O NAT do roteador dá uma porta diferente para cada servidor | Uma página em casa ou em um escritório se encontra com o computador remoto.<br>Um celular em uma rede móvel precisa da opção ③ |
| O programa diz `The router of this computer lets in only what it asked for` ao iniciar | O roteador descarta o tráfego de um endereço e porta para os quais o computador remoto não enviou nada. Servidores STUN responderam de outro endereço deles, como o programa pediu, e nada passou | O mesmo que na linha acima.<br>Uma página em casa ou em um escritório se encontra com o computador remoto.<br>Um celular em uma rede móvel precisa da opção ③ |
| O programa diz `This page will not meet this computer directly` | O roteador é como nas duas linhas acima, e a rede da página dá a ela uma nova porta para cada endereço | Use a opção ③ ou a página no Wi-Fi |

**A página**

| O que você vê | Por quê | O que fazer |
|:--|:--|:--|
| A página aberta de um site `https://` não conecta | Uma página assim só pode conectar a `wss://`, mas o programa fala `ws://` (ele criptografa por conta própria) | Abra a página a partir do disco ou de um site `http://` |
| O login falha, e a página diz que a conexão está fechada | A página e o programa são de versões diferentes, e eles não funcionam juntos | Use a página que o programa dá, porque o programa serve a sua própria página.<br>Uma cópia salva do arquivo da página deve ser da mesma versão que o programa |
| Uma taxa de quadros baixa em um monitor grande | A placa gráfica do computador remoto não tem um codificador de vídeo | Ative **Ajuste** e reduza a sua janela |

**Um celular**

| O que você vê | Por quê | O que fazer |
|:--|:--|:--|
| `✋ O celular ainda não permite controle` | O controle está desativado nas configurações de acessibilidade do celular.<br>Alguns celulares, entre eles os da Xiaomi, o desativam quando uma nova versão do app é instalada | O usuário remoto o ativa, veja [O que permitir no celular](#what-to-allow-on-the-phone) |
| A chave do controle está cinza | O Android restringe um app instalado a partir de um arquivo | **Configurações → Apps → AdHoc RemoteDesk → ⋮ → Permitir configurações restritas** e depois ative a chave |
| A página não mostra mais a tela do celular | O celular bloqueou, ou alguém interrompeu a exibição pela barra do sistema. A notificação do app avisa | Abra o AdHoc RemoteDesk no celular e pressione **Show this screen** de novo |
| As marcas não aparecem | **Exibir sobre outros apps** (Display over other apps) está desativado para o AdHoc RemoteDesk | No app, pressione **Allow** ao lado de **Marks over the screen** |
| Uma imagem colada não aparece | O app em primeiro plano não aceita imagens nesse campo | Cole a imagem em um app que aceita imagens, por exemplo um mensageiro ou um app de notas |
| A tela de um app está preta na página | O app oculta a tela dele da captura, por exemplo um app de banco, de pagamento ou de senhas | Nada ajuda, porque o Android não deixa nenhum programa ver essa tela |

<a id="limits"></a>

## Limites

**Computadores**

- Sem o serviço, o programa não alcança a tela de login, o Ctrl+Alt+Del nem as confirmações do Windows (UAC), porque ele
  roda na sessão do usuário remoto. Com o serviço ([Iniciar com o Windows](#start-with-windows)), ele alcança.
- O serviço existe só no Windows. No Linux e no macOS, o programa não inicia sozinho com o sistema.
- A privacidade existe só no Windows 10, versão 2004, e posteriores.
- O programa impede sozinho que o computador entre em suspensão enquanto roda. Uma suspensão pedida à mão, ou uma tampa fechada, ele não
  consegue impedir: um computador em suspensão não deixa ninguém entrar, mas o Wake-on-LAN pode acordá-lo.
- No Linux, a placa gráfica codifica o vídeo quando o driver dela oferece VA-API. Sem VA-API, o processador o codifica, então um
  monitor grande dá menos quadros por segundo. O Windows faz o mesmo quando a placa gráfica não tem um codificador de vídeo.
- No Windows, o programa desliga o modo QuickEdit do console dele enquanto roda, e o liga de novo quando o programa termina. Assim, um clique ou uma seleção com o
  mouse na janela não para o programa.
- No Linux com Wayland, **Ajuste** não faz nada e as marcas não aparecem.
- No Linux com X11 e no macOS, o toque funciona como o mouse.
- O seu microfone toca nos alto-falantes do computador remoto, então os programas no computador remoto não o ouvem como um
  microfone.
- No Linux, uma imagem copiada no computador remoto chega à página em até um segundo, porque o programa verifica a área de transferência
  em intervalos.

**O painel de arquivos: alterações**

- Um pedido altera no máximo 256 itens. Um visualizador tem uma alteração por vez, e uma alteração que dura mais de 10 minutos é interrompida.
- Uma alteração nunca sobrescreve. Um movimento ou uma cópia para uma pasta onde o nome já existe falha para esse item.
- Uma pasta não pode ir para dentro de si mesma. Um link, uma junction e outro reparse point não são seguidos: a cópia de uma pasta que tem um
  dentro falha, e o programa remove o que tinha copiado.
- Um movimento de um disco para outro é uma cópia, uma verificação da contagem e dos bytes e depois uma exclusão da origem para a lixeira.
  Quando a lixeira recusa, o programa remove a cópia e a origem continua.
- No Windows, Excluir usa a lixeira do disco do item. O item precisa estar em um disco fixo, o caminho dele precisa ter menos
  de 259 caracteres (as outras ações do painel aceitam caminhos de até 4096 caracteres, veja abaixo), a lixeira precisa estar
  ativada e o item precisa caber nela. Depois da chamada, o programa verifica se o item
  sumiu e se a lixeira tem um registro dele. Quando uma verificação falha, a resposta é uma falha, e o programa nunca exclui de vez.
  A verificação pode não funcionar quando o programa roda como o serviço do Windows, porque o shell do Windows não suporta serviços.
- No Linux, no macOS e no Android, um movimento que não deve sobrescrever verifica o nome primeiro e depois move, então um arquivo criado nesse instante
  por outro programa pode ser sobrescrito.
- Um celular não tem lixeira, então Excluir não funciona nele.

**Celulares**

- O celular precisa do Android 10 ou posterior. O Android pede permissão para mostrar a tela a cada início e interrompe a exibição quando
  o celular bloqueia.
- A tela de bloqueio e as telas do sistema que se ocultam da acessibilidade não recebem entrada. Apps que ocultam a tela aparecem como pretos.
- Um celular não tem ponteiro que paira, então o mouse só se move enquanto o botão dele está pressionado. O teclado digita texto, não teclas.
- Os arquivos não vão pela área de transferência de um celular que é o computador remoto: o Android não tem ali uma lista de arquivos. Use os
  botões de arquivos.

**Em todo lugar**

- O som usa cerca de 128 kbit/s enquanto algo toca, o microfone cerca de 32 kbit/s. O silêncio não é enviado.
- A área de transferência carrega texto, imagens (PNG, até 16 MB) e arquivos.
- O Wake-on-LAN precisa de outro computador da mesma rede com o programa rodando, e do Wake-on-LAN ativado na placa de rede
  do computador a acordar.
- A pasta de recebimento e **Salvar aqui** com uma pasta só funcionam no Chrome e no Edge em um computador. Nos outros, os arquivos chegam como
  downloads, um a um.
- O rótulo perto do ponteiro e a soltura sobre uma pasta sob ele precisam de um computador remoto com Windows.

**O painel de arquivos: listas, nomes e transferências**

- Cada resposta de uma listagem tem no máximo 500 entradas, e menos quando os nomes são longos: os nomes de uma resposta têm cerca de 128 KiB no máximo. O visualizador
  pede a parte seguinte até a resposta dizer que não há mais.
- Uma pasta com mais de 50 000 entradas não é listada. Uma listagem que leva mais de 5 segundos é interrompida.
- Um visualizador pode ter 4 pedidos de listagem no painel ao mesmo tempo, e todos os visualizadores juntos 32. O programa responde aos outros com uma resposta de
  ocupado, e o painel diz **O computador está ocupado. Tente de novo em instantes.**
- Um caminho tem no máximo 4096 caracteres e no máximo 64 partes. Um nome tem no máximo 255 caracteres. Um caminho tem `/` entre as partes.
  No Windows ele começa com a letra de uma unidade, como `C:/`. Um nome com `<>:"|?*`, um nome que termina com ponto ou espaço e um
  nome de dispositivo (como `CON` ou `NUL`) não são nomes de arquivos para o painel.
- Um nome com um caractere de controle ou uma marca de direção, e um nome com mais de 255 caracteres, aparece com a marca � no lugar
  de cada um desses caracteres. O painel não consegue abrir esse arquivo ou pasta.
- Uma pasta levada do painel, e os arquivos de uma colagem do computador remoto, têm no máximo 100 000 arquivos, e nenhum limite de bytes: o disco do seu dispositivo
  diz quando está cheio. Uma pasta com mais arquivos é recusada, e uma colagem de mais arquivos envia os primeiros 100 000. O painel não leva um disco inteiro. Um grupo
  de arquivos vai em uma transferência, e uma segunda transferência não pode começar até a primeira terminar.
- Uma nova pasta é criada com um nome que está livre. Se o nome está ocupado, o painel avisa e não cria nada.
- O painel começa com os discos e os atalhos (Desktop, Downloads, Documents, Pictures) do usuário no console.

**As opções**

- A opção ② raramente funciona em dados móveis, porque a operadora não dá ao celular um endereço público.
- A opção ③ funciona somente em IPv4, como o AdHoc Relay. O computador remoto não pode entrar em suspensão (veja [Pelo AdHoc Relay](#way-3)). Com
  uma porta dinâmica, o código muda a cada início do programa: só uma porta fixa o mantém depois de uma reinicialização.
- A opção ④ com um código funciona somente em IPv4 e TCP, na porta de `--listen`. Se o programa pede ao roteador por UPnP, o roteador
  pode dar uma porta diferente por fora, e o código mostra essa porta.
- A opção ④ com dois códigos precisa de um novo par de códigos para cada visualizador e depois de cada interrupção. Ela não tem relay (TURN), então estes casos
  precisam da opção ③:
  - dois NATs simétricos,
  - um celular em uma rede móvel e um roteador que só deixa entrar o que ele pediu.

<a id="building"></a>

## Compilação

O GitHub compila tudo. Cada execução de [`build.yml`](../../.github/workflows/build.yml) cria:

- o programa para Windows, Linux e macOS, cada um com a biblioteca de criptografia dele ao lado,
- o instalador de cada programa do Windows, e o pacote `.deb` para Debian e Ubuntu,
- `THIRD_PARTY_NOTICES.md` e `SHA256SUMS.txt`, o SHA-256 de cada arquivo da versão publicada,
- o app Android (`android/`), com o programa como biblioteca dele, para as ABIs arm64-v8a, armeabi-v7a e x86_64,
- a página.

Quando um push para `main` passa em todas as compilações, o workflow publica os resultados como a versão publicada da versão em
`host/Cargo.toml` (`v1.0.0`). Uma nova versão recebe uma publicação própria. Quando a mesma versão é compilada de novo, os novos arquivos
substituem os arquivos da publicação dela.

Para compilar localmente:

```text
cd host
cargo build --release --locked     the program: host/target/release/adhoc-remotedesk

cd viewer
npm ci
npm run build                      the page: viewer/AdHocRemoteDesk.html, one file; viewer.html with viewer.js beside it
npm run pictures                   the pictures of this README: docs/*.svg
```

`--locked` e `npm ci` compilam com as versões de `host/Cargo.lock` e `viewer/package-lock.json`, e falham quando um arquivo de bloqueio não combina com o manifesto
dele. Para pegar versões mais novas, execute `cargo update` em `host` ou `npm update` em `viewer`. Depois execute `node packaging/notices.mjs` a partir da raiz do
repositório, para refazer `THIRD_PARTY_NOTICES.md` e `third-party/`.

A compilação do programa também coloca a biblioteca de criptografia ao lado do programa. Ela pega o arquivo da versão publicada em que `host/adhoc-crypto.lock` confia,
e confere o SHA-256 do arquivo. Quando o hash não é o listado, a compilação para e apaga o arquivo. Para confiar em uma versão mais nova do adhoc-crypto, confira o
commit e os arquivos dela, ponha os hashes e o commit dela em `host/adhoc-crypto.lock` (o cabeçalho desse arquivo diz como) e teste a compilação em cada sistema.
Três variáveis de ambiente mudam isso:

| Variável | O que faz |
|:--|:--|
| `ADHOC_CRYPTO=off` | A compilação não baixa nenhuma biblioteca: ponha a sua própria biblioteca ao lado do programa |
| `ADHOC_CRYPTO_URL` | A compilação baixa a biblioteca deste endereço, por exemplo a sua própria compilação. Ela não confere o arquivo, a menos que `ADHOC_CRYPTO_SHA256` dê o hash |
| `ADHOC_CRYPTO_SHA256` | O hash de 64 dígitos hexadecimais que o arquivo deve ter, no lugar do hash de `host/adhoc-crypto.lock` |

No Linux, instale estas bibliotecas antes de compilar o programa:

```text
sudo apt-get install pkg-config clang libclang-dev libpipewire-0.3-dev libspa-0.2-dev libpulse-dev nasm
```

<details>
<summary>O app Android e a assinatura dele</summary>

Para compilar o app Android, você precisa do [Android NDK](https://developer.android.com/ndk) e do
[cargo-ndk](https://github.com/bbqsrc/cargo-ndk). A biblioteca de criptografia vem da própria publicação dela e vai ao lado do programa,
com o nome que o app carrega. O script `packaging/adhoc-crypto.sh` pega o arquivo da publicação em que `host/adhoc-crypto.lock` confia e confere o SHA-256 dele:

```text
cd host
cargo ndk -t arm64-v8a --platform 29 rustc --lib --release --crate-type cdylib
cp target/aarch64-linux-android/release/libadhoc_remotedesk.so ../android/src/main/jniLibs/arm64-v8a/
sh ../packaging/adhoc-crypto.sh fetch adhoc-crypto-android-arm64.so ../android/src/main/jniLibs/arm64-v8a/libadhoc-crypto-0.1.so

cd android
gradle assembleRelease             the app: android/build/outputs/apk/release/
```

O workflow assina o APK de release com a chave dos segredos do repositório: `ANDROID_KEYSTORE`, `ANDROID_KEYSTORE_PASSWORD`
e `ANDROID_KEY_ALIAS`. Como resultado, uma nova versão se instala sobre a anterior. Sem esses segredos, uma chave de depuração assina o
APK.

</details>

Depois de mudar a tabela de teclas (`keymap/dom_code_data.inc`), execute `node keymap/gen.mjs`.

<details>
<summary>As pastas e os arquivos</summary>

- [`RemoteDesk.cs`](../../RemoteDesk.cs): a descrição do protocolo que o programa e a página usam.
- [`host/`](../../host): o programa, em Rust.
  - `src/relay.rs`: a opção ③, o código do relay e o que o programa faz com uma conexão depois do encontro. O encontro em si fica
    no runtime do AdHoc, em `protocol/lib/network/TCP/relay.rs`.
  - `src/portmap.rs`: a opção ④, a porta do roteador, por UPnP, NAT-PMP e PCP.
  - `src/direct.rs`: a opção ④, WebRTC com o [str0m](https://github.com/algesten/str0m).
- [`viewer/`](../../viewer): a página, em TypeScript.
  - `src/direct.ts`: a opção ④.
  - `src/scene.ts`: a imagem da página, em um estilo desenhado à mão feito com o [Rough.js](https://roughjs.com), com o texto na
    fonte [Coming Soon](https://fonts.google.com/specimen/Coming+Soon).
- [`android/`](../../android): o app do celular, em Kotlin. Ele captura a tela e o som com o MediaProjection, controla o celular
  pelo serviço de acessibilidade dele (`ControlService.kt`) e desenha as marcas sobre outros apps. O programa é a biblioteca do app,
  `libadhoc_remotedesk.so`, compilada a partir de `host/` (`src/android/`).
- [`keymap/`](../../keymap): a tabela de teclas do teclado.
- [`docs/`](../): as imagens deste README. `npm run pictures` as desenha a partir do próprio código da página, então elas mostram a página como
  ela é e se movem sozinhas, como a página.

</details>

<a id="generate"></a>

<details>
<summary>Gerar o código do protocolo de novo</summary>

Depois de mudar `RemoteDesk.cs`, gere o código do protocolo de novo com o AdHocAgent:

```text
AdHocAgent RemoteDesk.cs generated
```

O AdHocAgent coloca o código em `host/protocol` e `viewer/protocol` pelas rotas em `generated/RemoteDesk.md`. Em uma cópia nova
do repositório, esse arquivo ainda não tem rotas. Para adicioná-las:

1. No fim da linha `Machine`, adicione `[](/<folder of the repository>/host/protocol/)`.
2. No fim da linha `Viewer`, adicione `[](/<folder of the repository>/viewer/protocol/)`.
3. No mesmo arquivo, ative a etapa do rustfmt: mude o `regexp-off` dela para `regexp`.
4. Execute o AdHocAgent em `RemoteDesk.md`.

A pasta `generated/` fica fora do repositório, porque os caminhos dela pertencem a um único computador.

</details>

<details>
<summary>Vídeo, som e o Web Worker</summary>

O vídeo e o som usam código escrito à mão, não os packs gerados, para que um quadro ou um pacote não aloque memória:

- `Machine.VideoPacket` nos dois lados: `Frame` em `host/src/video.rs` e em `viewer/src/worker/video.ts`.
- `AudioPacket` na página: `Sound` em `viewer/src/worker/sound.ts`.

O codec e a velocidade do vídeo seguem os visualizadores:

- `Viewer.Hello.codecs` lista os codecs que a página decodifica. Para cada monitor, `host/src/video.rs` escolhe o melhor codec que
  os codificadores da plataforma (`codecs()` em `host/src/<platform>/video.rs`) e todos os visualizadores dele têm. `Machine.VideoFormat.codec`
  informa à página qual ela recebe.
- `Congestion` em `host/src/video.rs` define a taxa de bits a partir dos tempos de ida e volta que os visualizadores informam. `Viewer.VideoControl.max_kbps`
  é o limite que o botão **Dados** define.

`RemoteDesk.cs` lista esses packs depois de `--` nos comentários dos hosts. O programa nomeia o tipo dele no bloco `_allocator`
de `host/protocol/gen/machine.rs`, e um bloco editado permanece quando o AdHocAgent gera o código de novo.

A conexão da página roda em um Web Worker (`viewer/src/worker/`). A própria página cuida da tela, dos botões e da entrada
(`viewer/src/*.ts`). `npm run build` coloca os dois em `viewer.js` e depois coloca `viewer.js` em `AdHocRemoteDesk.html`.

</details>

<a id="license"></a>

## Licença

O AdHoc RemoteDesk é licenciado sob a [PolyForm Shield License 1.0.0](../../LICENSE).

Você pode usá-lo, alterá-lo e entregá-lo a outras pessoas para qualquer fim, exceto para oferecer um produto que concorra com ele. A concorrência é julgada pela função: um produto que faz o mesmo trabalho concorre, mesmo quando é gratuito.

A biblioteca de execução do protocolo em `host/protocol/lib` e `viewer/protocol/lib` tem a mesma licença. O código que o AdHoc gerou (as pastas `gen`) não tem nenhuma restrição. As partes de terceiros mantêm as próprias licenças.

O software de terceiros no programa, na página e no app, e as licenças dele: [THIRD_PARTY_NOTICES.md](../../THIRD_PARTY_NOTICES.md).
