<!-- english: 09bdbb0e9178 -->

# std.vytra no nível baixo

Programas com janelas, desenhados com a [Vytra UI](https://github.com/Vicente-PIlonetto/VytraUI). Importe-a com `import std.vytra`. Ela tem as mesmas funções nos níveis [alto](std-vytra-high.md) e [médio](std-vytra-medium.md).

Por enquanto ela abre janelas no Linux. Windows e macOS vêm em seguida.

![Uma janela com um campo, um botão e uma lista de tarefas, em cores escuras](images/window.jpg "A janela do [exemplo](examples.md) com uma lista de tarefas.")

| Função | Dá | |
| --- | --- | --- |
| `vytra.run(title, app, width, height, theme)` |  | Abre uma janela que mostra `app`, e retorna quando a pessoa a fecha. Ela tem 800 por 600 pontos se você não disser outro tamanho |
| `vytra.title(text)` | Um elemento | O título da janela ou de uma parte dela |
| `vytra.text(text, muted)` | Um elemento | Um texto. Com `muted`, ele fica mais discreto |
| `vytra.button(label, click, primary, ghost, enabled)` | Um elemento | Chama `click` quando é apertado |
| `vytra.field(label, value, change, hint, error, placeholder, secret, enabled)` | Um elemento | Uma linha para escrever. Chama `change` com o novo texto a cada vez que ele muda |
| `field.on_enter(call)` | Um elemento | O mesmo campo, que também chama uma função quando a pessoa aperta Enter |
| `vytra.row(children)` | Um elemento | Elementos lado a lado. Os que não cabem vão para a linha seguinte |
| `vytra.column(children)` | Um elemento | Elementos um abaixo do outro |
| `vytra.card(title, children)` | Um elemento | Uma superfície com um título, que pode ser vazio |
| `vytra.Screen(app)` | `vytra.Screen` | O que `app` mostra, sem uma janela, para testes |

Tudo depois dos dois primeiros de um botão, e dos três primeiros de um campo, pode ser deixado de fora.

## Uma primeira janela

Uma classe feita a partir de `vytra.View` guarda os dados do programa, e o seu `view` diz o que a janela mostra com esses dados agora. Depois de cada coisa que a pessoa faz, `view` é chamado de novo, e a janela muda só o que está diferente. Assim não há nada para atualizar à mão: mude os dados, e a janela acompanha.

A janela abre com `aion run`. `aion test` roda o teste, que não precisa de janela:

```aion test
```

```output
```

## Campos

Um campo mostra o `value` que você dá a ele. Guarde em `change` o que a pessoa escreveu, ou o campo volta ao que tinha. Você pode mudar o texto ali, por exemplo para tirar espaços. Um `error` toma o lugar do `hint` e deixa o campo vermelho.

```aion test
```

```output
```

## Temas

`theme` é `"auto"`, que segue o sistema, `"dark"`, `"light"` ou `"oled"`, com o fundo preto.

## Testes

`vytra.Screen` faz o que uma pessoa faria: `click(label)` aperta um botão, `write_in(label, text)` escreve em um campo, `enter(label)` aperta Enter nele, e `texts()` dá todos os textos do primeiro ao último. Um botão que não existe ou está desativado é um [erro](errors.md).

## O que saber

- O Linux precisa do WebKitGTK 6.0: `webkitgtk-6.0` no Arch, `libwebkitgtk-6.0-4` no Debian e no Ubuntu, `webkitgtk6.0` no Fedora. Se ele faltar, `run` falha com um erro que diz isso.
- O navegador que faz parte do sistema desenha a janela, então um programa é pequeno, mas uma janela simples usa cerca de 200 MB de memória.
- A janela não responde enquanto uma função sua roda. Faça-as curtas.
- A página da janela não recebe nada da rede, e mostra os textos como são, também os que têm `<` e `>`.
- Só a primeira [thread](threads.md) de um programa pode abrir uma janela, uma de cada vez.
- Um erro que nada trata em `click`, `change` ou `view` fecha a janela e sai de `run`.
