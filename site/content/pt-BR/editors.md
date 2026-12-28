<!-- english: 913ecba649c9 -->

# Editores

`isimud lsp` conta a um editor o que o compilador sabe sobre o seu código. Qualquer editor que fale o [Language Server Protocol](https://microsoft.github.io/language-server-protocol/) pode usá-lo.

## O que funciona

| Recurso | O que faz |
| --- | --- |
| Erros | Mostra os erros e [avisos](command-line.md#warnings) do compilador enquanto você digita, também em arquivos que importam o que você muda |
| Sugestões | Lista os nomes, campos, métodos, tipos e palavras reservadas que cabem onde você está |
| Imports que faltam | Adiciona o `import` de um módulo da biblioteca quando você escolhe uma sugestão depois do nome dele, como em `io.`, ou uma correção rápida no erro |
| Passar o mouse | Mostra o tipo de uma variável ou como uma função é declarada, e o comentário logo acima dela |
| Ir para a definição | Vai para onde um nome é declarado, em qualquer arquivo |
| Encontrar referências | Encontra um nome no [projeto](command-line.md#projects) inteiro, ou nos arquivos abertos fora de um |
| Estrutura | Lista os tipos, funções, constantes e variáveis de um arquivo |
| Formatar | Escreve o arquivo como [`isimud fmt`](command-line.md#format-code) |
| Nível | Escreve o arquivo em [outro nível](command-line.md#change-the-level-of-a-file), no VS Code |
| Indentação | Leva `else`, `elif`, `except` e `finally` para o lugar enquanto você digita, e também a linha depois de um `return`, em arquivos high-level |

Vale o texto que está no editor, mesmo que não esteja salvo.

Há limites:

- A biblioteca padrão fica dentro do compilador, então passar o mouse explica os nomes dela, mas não há um arquivo para abrir.
- Uma função com parâmetros sem tipo só é entendida pelas chamadas. Se nada a chama, sabe-se menos sobre o que há nela.
- Ainda não dá para renomear.

## VS Code

A extensão também colore o código, adiciona um botão que executa o arquivo aberto e pode [parar em uma linha](debugging.md#vs-code). [Instale-a](install.md#set-up-vs-code) a partir do repositório.

Ela procura o compilador no `PATH` e em `~/.isimud/bin`. Depois de um `isimud update`, recarregue a janela para usar a versão nova.

## Neovim

Com o Neovim 0.11 ou mais novo, adicione isto ao `init.lua`:

```lua
```

## Outros editores

Configure o editor para iniciar `isimud lsp` em arquivos que terminam em `.imud`. Ele conversa pela entrada e saída padrão e não precisa de opções.

Foi testado com o VS Code e o Neovim. Se não funcionar no seu, [abra uma issue](https://github.com/Vicente-PIlonetto/Isimud/issues).
