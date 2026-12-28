<!-- english: 3a2b3ff04150 -->

# std.os.windows no nível médio

Para o que só o Windows tem: o registro, os discos e os administradores dele. Importe-a com `import std.os.windows`. Ela tem as mesmas funções nos níveis [alto](std-os-windows-high.md) e [baixo](std-os-windows-low.md).

| Função | Dá | |
| --- | --- | --- |
| `windows.read_text(key, name)` | `string` | Um valor com texto. Variáveis nele, como `%TEMP%`, são trocadas se o valor é do tipo que as tem |
| `windows.read_number(key, name)` | `int` | Um valor com um número inteiro |
| `windows.has_value(key, name)` | `bool` | Se existe esse valor |
| `windows.write_text(key, name, value)` |  | Escreve um valor, e cria a chave se ela não existir |
| `windows.write_number(key, name, value)` |  | O mesmo para um número |
| `windows.value_names(key)` | `list[string]` | Os nomes dos valores de uma chave |
| `windows.key_names(key)` | `list[string]` | Os nomes das chaves dentro dela |
| `windows.delete_value(key, name)` |  | Apaga um valor. Nada acontece se não houver |
| `windows.delete_key(key)` |  | Apaga uma chave e os valores dela, a não ser que haja outras chaves dentro |
| `windows.drives()` | `list[string]` | Os discos, como `C:/` |
| `windows.is_administrator()` | `bool` | Se o programa tem os direitos de um administrador |

Em outros sistemas todas estas funções falham, o que lança um [erro](errors.md): a função que as chama tem `throws`, ou trata o erro com `try`. Um arquivo que usa o tipo `string` também precisa de [`std.string`](std-string-medium.md). O programa ainda compila lá, então um mesmo programa pode servir para todos os sistemas. Pergunte antes a [`os.name()`](std-os-medium.md). Este mostra o que aparece no Linux e no macOS:

```isimud
~ "This needs Windows" => "Isto precisa do Windows"
```

```output
Isto precisa do Windows
```

## Chaves

Uma chave é escrita como no editor do registro, por exemplo `HKEY_CURRENT_USER\Software\MyGame`. Em um texto de um programa, cada `\` é escrita duas vezes. `HKCU` significa `HKEY_CURRENT_USER`, `HKLM` significa `HKEY_LOCAL_MACHINE`, e `HKCR`, `HKU` e `HKCC` as outras três.

- Guarde as configurações do seu programa em `HKEY_CURRENT_USER\Software`. Só administradores podem escrever em `HKEY_LOCAL_MACHINE`.
- O nome vazio é o valor padrão de uma chave.
- Maiúsculas e minúsculas são iguais nos nomes de chaves e valores.

## Limites

- `write_number` ocupa 32 bits para um número de 0 a 4294967295, como a maioria dos programas espera, e 64 para os outros.
- Só textos e números podem ser lidos. `has_value` também encontra valores de outros tipos.
- Antes de mudar o que pertence ao Windows ou a outros programas, guarde uma cópia: um valor errado pode impedir que eles iniciem.
