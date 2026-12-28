<!-- english: 9877b3605f2d -->

# Instalação

São poucos passos, e não é preciso saber programar. Você instala duas coisas: o Isimud e o [clang](https://clang.llvm.org), uma ferramenta gratuita que o Isimud usa para transformar seus programas em executáveis.

Vá para o seu sistema: [Windows](#windows), [Linux](#linux) ou [macOS](#macos). Depois, [faça o primeiro programa](#check-that-it-works) e [configure um editor](#set-up-vs-code). Se um passo falhar, veja [o que pode dar errado](#if-something-goes-wrong).

Se você tem a AION, o nome antigo do Isimud, faça o mesmo. O instalador fica no lugar dela e mantém seus programas.

## Windows

1. Baixe o [isimud-setup.exe](https://github.com/Vicente-PIlonetto/Isimud/releases/latest/download/isimud-setup.exe).
2. Abra o arquivo. O Windows pode dizer que protegeu o computador, porque o instalador não é assinado. Clique em *Mais informações* e depois em *Executar assim mesmo*.
3. Escolha o idioma, aceite a licença e deixe a pasta como está.
4. Na lista de tarefas, deixe tudo marcado. *Instalar o clang* e *Instalar as ferramentas de C++ do Visual Studio* só aparecem se o seu computador não tiver esses programas, e o Isimud precisa dos dois.
5. Clique em *Instalar*. Uma janela abre para cada uma dessas ferramentas, e o Windows pede permissão. As ferramentas de C++ têm vários GB, então este passo pode demorar.
6. Quando terminar, abra o menu Iniciar, digite `terminal` ou `powershell` e aperte Enter. Use uma janela nova, pois as que já estavam abertas ainda não conhecem o Isimud.
7. [Confira se funciona](#check-that-it-works).

O instalador precisa do Windows 10 ou 11 de 64 bits.

### Sem a janela do instalador

Estas linhas fazem o mesmo no PowerShell. Pule as duas primeiras se você já tem o clang e as ferramentas de C++:

```powershell
```

Depois abra uma janela nova do PowerShell e [confira se funciona](#check-that-it-works). O Isimud procura o clang no `PATH` e na pasta onde o LLVM o instala.

## Linux

**1. Abra um terminal.** Na maioria dos sistemas, `Ctrl` + `Alt` + `T` faz isso, ou procure *Terminal* entre os programas.

**2. Instale o clang.** Copie a linha do seu sistema, cole no terminal com `Ctrl` + `Shift` + `V` e aperte Enter. Ela pede a sua senha, que não aparece enquanto você digita:

| Sistema | Comando |
| --- | --- |
| Ubuntu, Debian, Mint | `sudo apt-get install clang curl` |
| Fedora | `sudo dnf install clang` |
| Arch, Manjaro | `sudo pacman -S clang` |

O Isimud precisa do clang 18 ou mais novo. O Ubuntu 24.04 e o Debian 13 já têm, e [os mais antigos precisam de mais um passo](#if-something-goes-wrong).

**3. Instale o Isimud.** Esta linha o baixa para uma pasta do seu usuário, sem pedir senha:

```bash
```

**4. Feche o terminal e abra um novo,** para que ele encontre o Isimud. Depois [confira se funciona](#check-that-it-works).

## macOS

**1. Abra um terminal.** Aperte `Cmd` + `Espaço`, digite `terminal` e aperte Enter.

**2. Instale o clang.** Ele vem com as ferramentas da Apple. Cole esta linha, aperte Enter e clique em *Instalar* na janela que abrir:

```bash
```

**3. Instale o Isimud.** Esta linha o baixa para uma pasta do seu usuário. É preciso um Mac com Apple silicon, ou seja, M1 ou mais novo:

```bash
```

**4. Feche o terminal e abra um novo,** para que ele encontre o Isimud. Depois [confira se funciona](#check-that-it-works).

## Confira se funciona

No terminal novo, digite isto e aperte Enter:

```bash
```

Aparece `isimud 0.10.0`, ou uma versão mais nova. Agora crie o primeiro programa e execute:

```bash
```

A última linha mostra `Hello, Isimud!`. O programa está no arquivo `src/main.izu` da pasta `hello`, e é só isto:

```isimud
```

```output
```

Troque o texto entre as aspas, salve o arquivo e use `isimud run` de novo. Em seguida, [escolha um nível](levels.md#choose-one-to-learn) e aprenda a linguagem a partir dele.

## Configure o VS Code

A extensão colore o código Isimud, mostra erros e tipos, sugere o que cabe onde você está e adiciona um botão que executa o arquivo aberto. Estas linhas baixam e instalam a extensão, em qualquer pasta. No Windows, no PowerShell:

```powershell
```

No Linux e no macOS:

```bash
```

Sem terminal, baixe o [isimud-lang.vsix](https://github.com/Vicente-PIlonetto/Isimud/releases/latest/download/isimud-lang.vsix), abra a aba Extensões do VS Code e escolha *Instalar do VSIX...* no menu `...` dela.

Se a extensão não encontrar o compilador, coloque o caminho completo dele em `isimud.path`, nas configurações.

[Outros editores](editors.md) também funcionam.

## Se algo der errado

**`isimud` não é encontrado.** Confira se escreveu certo, com `d` no final. Depois abra um terminal novo, pois os que já estavam abertos continuam com o `PATH` antigo. Se você usa um shell diferente de zsh, bash ou fish, adicione `~/.isimud/bin` ao `PATH` dele.

**``cannot run `clang` ``.** O clang não está instalado ou tem outro nome. Instale-o, ou defina `ISIMUD_CLANG` com o nome ou o caminho completo dele:

```bash
```

**O `clang` é antigo demais.** O Isimud precisa do clang 18 ou mais novo, e o pacote do Debian 12 e do Ubuntu 22.04 é mais antigo. Instale um de [apt.llvm.org](https://apt.llvm.org) e defina `ISIMUD_CLANG` com o nome dele, como acima.

**O clang não encontra o linker, ou um arquivo como `stdio.h`, no Windows.** Instale as ferramentas de C++ do Visual Studio, como explicado [acima](#windows).

## Atualize

No Linux, no macOS e no Windows:

```bash
```

O comando baixa a versão mais nova e troca o compilador, depois de conferir que o novo funciona. Se algo falhar, o que você tem continua lá. `isimud update --check` só diz se há uma versão mais nova. O [changelog](https://github.com/Vicente-PIlonetto/Isimud/blob/main/CHANGELOG.md), em inglês, conta as novidades. Até a primeira versão estável, uma versão nova pode mudar como a linguagem funciona.

Se você compilou o Isimud a partir do código, o comando compila o código mais novo. Para passar a usar as versões prontas, instale uma como explicado acima.

## Remova

No Linux e no macOS:

```bash
```

No Windows, se você usou o `isimud-setup.exe`, remova o Isimud nas configurações, em *Aplicativos*. Se usou o PowerShell:

```powershell
```

Isso remove o compilador e a entrada no `PATH`.

## O que o instalador muda

- Coloca o compilador em `~/.isimud/bin`. Para usar outra pasta, defina `ISIMUD_HOME` antes de executá-lo.
- Adiciona essa pasta ao seu `PATH`. No Linux e no macOS, é uma linha no arquivo de inicialização do seu shell: zsh, bash e fish têm o seu, e outros shells usam `~/.profile`. No Windows, é uma entrada no `PATH` do seu usuário.

- O `isimud-setup.exe` também dá aos arquivos `.izu` o ícone deles. Você pode dispensar isso e a mudança no `PATH`.

A partir de uma cópia do repositório, `./install.sh --no-path`, ou `install.ps1 -NoPath` no Windows, não mexe no `PATH`.

## Sistemas testados

| Sistema | Situação |
| --- | --- |
| Linux em x86_64 | Testado a cada mudança, e precisa passar |
| macOS em Apple silicon | Testado a cada mudança |
| Windows | Testado a cada mudança |
| Qualquer outro | Não testado |

Há uma versão pronta para cada um destes sistemas. Em qualquer outro, [compile o Isimud a partir do código](#build-from-the-source).

## Compile a partir do código

Assim você tem o estado mais recente do projeto, antes de ele ser lançado. É preciso ter Git, clang e [Rust](https://rustup.rs) 1.85 ou mais novo. No Windows, o Rust também precisa das ferramentas de C++ do [Visual Studio Build Tools](https://visualstudio.microsoft.com/visual-cpp-build-tools/).

```bash
```

No Windows, a última linha é `powershell -ExecutionPolicy Bypass -File install.ps1`.
