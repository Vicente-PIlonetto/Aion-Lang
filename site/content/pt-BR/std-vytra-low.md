<!-- english: 639c494ccd5a -->

# std.vytra no nível baixo

Programas com janelas, desenhados com a [Vytra UI](https://github.com/Vicente-PIlonetto/VytraUI). Importe-a com `import std.vytra`. Ela tem as mesmas funções nos níveis [alto](std-vytra-high.md) e [médio](std-vytra-medium.md).

Ela abre janelas no Linux, no Windows e no macOS.

![Uma janela com um campo, um botão e uma lista de tarefas, em cores escuras](images/window.jpg "A janela do [exemplo](examples.md) com uma lista de tarefas.")

| Função | Dá | |
| --- | --- | --- |
| `vytra.run(title, app, width, height, theme, icon, glass)` |  | Abre uma janela que mostra `app`, e retorna quando a pessoa a fecha. Ela tem 800 por 600 pontos se você não disser outro tamanho |
| `vytra.title(text)` | Um elemento | O título da janela ou de uma parte dela |
| `vytra.text(text, muted)` | Um elemento | Um texto. Com `muted`, ele fica mais discreto |
| `vytra.button(label, click, primary, ghost, enabled)` | Um elemento | Chama `click` quando é apertado |
| `vytra.field(label, value, change, hint, error, placeholder, secret, enabled, lines)` | Um elemento | Uma linha para escrever, ou várias com `lines`. Chama `change` com o novo texto a cada vez que ele muda |
| `field.on_enter(call)` | Um elemento | O mesmo campo, que também chama uma função quando a pessoa aperta Enter |
| `vytra.row(children)` | Um elemento | Elementos lado a lado. Os que não cabem vão para a linha seguinte |
| `vytra.column(children)` | Um elemento | Elementos um abaixo do outro |
| `vytra.card(title, children)` | Um elemento | Uma superfície com um título, que pode ser vazio |
| `vytra.checkbox(label, checked, change, enabled)` | Um elemento | Algo ligado ou desligado. Chama `change` com um `bool` |
| `vytra.choice(label, names, selected, change, enabled)` | Um elemento | Um entre vários nomes. Chama `change` com a posição do escolhido, a partir de 0 |
| `vytra.tabs(names, selected, change, children)` | Um elemento | Nomes que mudam o que aparece abaixo deles. Os filhos são os do selecionado |
| `vytra.sidebar(names, selected, change, children, title)` | Um elemento | As partes de um programa, ao lado do que a selecionada mostra |
| `vytra.items(children)` | Um elemento | Uma lista de coisas, cada uma feita com `vytra.item` |
| `vytra.item(title, text, end, selected)` | Um elemento | Uma delas: o título, uma linha abaixo dele e um texto curto no fim |
| `vytra.badge(text, accent, danger)` | Um elemento | Um texto curto com borda, como um estado |
| `vytra.progress(label, done)` | Um elemento | Quanto já foi feito, de `0.0` a `1.0` |
| `vytra.loading(label)` | Um elemento | Algo que leva um tempo que ninguém sabe |
| `vytra.modal(title, children, close)` | Um elemento | Uma pergunta que vem antes do resto da janela. Chama `close` quando a pessoa aperta Escape |
| `vytra.toast(title, close, text, danger)` | Um elemento | Uma novidade em um canto. Chama `close` depois de alguns segundos, ou quando a pessoa a fecha. Com `danger`, ela fica até lá |
| `element.on_click(call)` | Um elemento | O mesmo elemento, que chama uma função quando é apertado. Para um `item` |
| `element.tip(text)` | Um elemento | O mesmo elemento, com um texto que aparece enquanto o ponteiro está sobre ele |
| `vytra.choose_file(kinds)` | `string` | Pede um arquivo e dá o caminho dele, ou um texto vazio se a pessoa desistir. `["png", "jpg"]` mostra só esses |
| `vytra.choose_new_file(name)` | `string` | Pergunta onde escrever um arquivo, que pode já existir |
| `vytra.choose_folder()` | `string` | Pede uma pasta |
| `vytra.refresh()` |  | Mostra a `view` de novo, a partir de qualquer thread |
| `vytra.Screen(app)` | `vytra.Screen` | O que `app` mostra, sem uma janela, para testes |

O que só muda a aparência, como `hint`, `enabled` ou `danger`, pode ser deixado de fora. Um `modal` e um `toast` aparecem enquanto `view` os dá, então é em `close` que o programa anota que eles se foram.

## Uma primeira janela

Uma classe feita a partir de `vytra.View` guarda os dados do programa, e o seu `view` diz o que a janela mostra com esses dados agora. Depois de cada coisa que a pessoa faz, `view` é chamado de novo, e a janela muda só o que está diferente. Assim não há nada para atualizar à mão: mude os dados, e a janela acompanha.

A janela abre com `isimud run`. `isimud test` roda o teste, que não precisa de janela:

```isimud test
```

```output
```

## Campos

Um campo mostra o `value` que você dá a ele. Guarde em `change` o que a pessoa escreveu, ou o campo volta ao que tinha. Você pode mudar o texto ali, por exemplo para tirar espaços. Um `error` toma o lugar do `hint` e deixa o campo vermelho.

```isimud test
```

```output
```

## Tarefas longas

A janela não responde enquanto uma função sua roda. Dê o que demora a uma [thread](threads.md), que anota até onde foi em um `Shared` e chama `vytra.refresh`. Enquanto isso, a janela continua funcionando:

```isimud test
```

```output
```

## Temas

`theme` é `"auto"`, que segue o sistema, `"dark"`, `"light"` ou `"oled"`, com o fundo preto.

Os cantos são retos e as superfícies são sólidas. Com `glass: true`, o que está atrás de uma superfície aparece através dela. O `icon` é o caminho de uma imagem PNG.

## Testes

`vytra.Screen` faz o que uma pessoa faria: `click(label)` aperta um botão, `write_in(label, text)` escreve em um campo, `enter(label)` aperta Enter nele, `check(label, is_on)` muda uma caixa de seleção, `choose(name)` escolhe uma aba, uma parte ou uma opção, `close(title)` fecha um `modal` ou um `toast`, `choose_next(path)` diz o que o próximo pedido de arquivo dá, e `texts()` dá todos os textos do primeiro ao último. Um botão que não existe ou está desativado é um [erro](errors.md).

## O que saber

- O Linux precisa do WebKitGTK 6.0: `webkitgtk-6.0` no Arch, `libwebkitgtk-6.0-4` no Debian e no Ubuntu, `webkitgtk6.0` no Fedora. O Windows precisa do WebView2, que o Windows 11 já tem. O macOS não precisa de mais nada. Se faltar algo, `run` falha com um erro que diz isso.
- O navegador que faz parte do sistema desenha a janela, então um programa é pequeno, mas uma janela simples usa cerca de 200 MB de memória.
- A página da janela não recebe nada da rede, e mostra os textos como são, também os que têm `<` e `>`.
- Só a primeira [thread](threads.md) de um programa pode abrir uma janela, uma de cada vez.
- Um erro que nada trata em `click`, `change` ou `view` fecha a janela e sai de `run`.
