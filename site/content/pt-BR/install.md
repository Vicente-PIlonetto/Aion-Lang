<!-- english: f8257dd01da3 -->

# Instalação

O instalador coloca o comando `isimud` em uma pasta do seu usuário, sem precisar de permissão de administrador. O Isimud também precisa do [clang](https://clang.llvm.org) 18 ou mais novo, que transforma seus programas em executáveis.

| Sistema | Situação |
| --- | --- |
| Linux em x86_64 | Testado a cada mudança, e precisa passar |
| macOS em Apple silicon | Testado a cada mudança |
| Windows | Testado a cada mudança |
| Qualquer outro | Não testado |

Há uma versão pronta para cada um dos sistemas testados. Em qualquer outro, [compile o Isimud a partir do código](#build-from-the-source).

## Linux e macOS

**1. Instale o clang** com o comando do seu sistema:

| Sistema | Comando |
| --- | --- |
| Debian, Ubuntu | `sudo apt-get install clang curl` |
| Fedora | `sudo dnf install clang` |
| Arch | `sudo pacman -S clang` |
| macOS | `xcode-select --install` |

**2. Instale o Isimud.**

```bash
```

**3. Abra um terminal novo** e [confira se funciona](#check-that-it-works).

## Windows

**1. Baixe** o [isimud-setup.exe](https://github.com/Vicente-PIlonetto/Isimud/releases/latest/download/isimud-setup.exe) e abra. Ele não é assinado, então o Windows pode avisar que o fornecedor é desconhecido. *Mais informações* mostra o botão para executar.

**2. Escolha o que instalar.** Se faltar o clang ou as ferramentas de C++ do Visual Studio, o instalador oferece baixá-los com o winget. O Isimud precisa dos dois para compilar programas.

**3. Abra um terminal novo** e [confira se funciona](#check-that-it-works).

Para fazer o mesmo sem a janela, no PowerShell:

```powershell
```

O Isimud procura o clang no `PATH` e na pasta onde o LLVM o instala.

## Confira se funciona

```bash
```

Isso mostra `isimud 0.9.0`. Agora salve isto como `hello.imud`:

```isimud
println("Olá, Isimud!")
```

```output
Olá, Isimud!
```

Depois execute com `isimud run hello.imud`. Em seguida, [escolha um nível](levels.md#choose-one-to-learn) e escreva o primeiro programa.

## O que o instalador muda

- Coloca o compilador em `~/.isimud/bin`. Para usar outra pasta, defina `ISIMUD_HOME` antes de executá-lo.
- Adiciona essa pasta ao seu `PATH`. No Linux e no macOS, é uma linha no arquivo de inicialização do seu shell: zsh, bash e fish têm o seu, e outros shells usam `~/.profile`. No Windows, é uma entrada no `PATH` do seu usuário.

- O `isimud-setup.exe` também dá aos arquivos `.imud` o ícone deles. Você pode dispensar isso e a mudança no `PATH`.

A partir de uma cópia do repositório, `./install.sh --no-path`, ou `install.ps1 -NoPath` no Windows, não mexe no `PATH`.

## Compile a partir do código

Assim você tem o estado mais recente do projeto, antes de ele ser lançado. É preciso ter Git, clang e [Rust](https://rustup.rs) 1.85 ou mais novo. No Windows, o Rust também precisa das ferramentas de C++ do [Visual Studio Build Tools](https://visualstudio.microsoft.com/visual-cpp-build-tools/).

```bash
```

No Windows, a última linha é `powershell -ExecutionPolicy Bypass -File install.ps1`.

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

## Se algo der errado

**`isimud` não é encontrado.** Abra um terminal novo, pois os que já estavam abertos continuam com o `PATH` antigo. Se você usa um shell diferente de zsh, bash ou fish, adicione `~/.isimud/bin` ao `PATH` dele.

**``cannot run `clang` ``.** O clang não está instalado ou tem outro nome. Instale-o, ou defina `ISIMUD_CLANG` com o nome ou o caminho completo dele:

```bash
```

**O `clang` é antigo demais.** O Isimud precisa do clang 18 ou mais novo, e o pacote do Debian 12 e do Ubuntu 22.04 é mais antigo. Instale um de [apt.llvm.org](https://apt.llvm.org) e defina `ISIMUD_CLANG` com o nome dele, como acima.

**O clang não encontra o linker, ou um arquivo como `stdio.h`, no Windows.** Instale as ferramentas de C++ do Visual Studio, como explicado [acima](#windows).
