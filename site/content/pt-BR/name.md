<!-- english: 35ebb5058fc4 -->

# O nome

Na Suméria, Isimud era o mensageiro de Enki, o deus da sabedoria e da água doce. Ele levava as palavras de Enki aos outros deuses e voltava com as respostas. Os acádios o chamavam de Usmu, e os hurritas, de Izzummi. É fácil encontrá-lo nas imagens antigas: ele tem dois rostos, um de cada lado da cabeça.

![Impressão de um selo: uma deusa alada, um deus que sai de uma montanha, um deus com correntes de água e peixes e, à direita, um deus com dois rostos](images/isimud-enki.jpg "Isimud, à direita, com um rosto para cada lado. Diante dele está Enki, com correntes de água e peixes. Detalhe do Selo de Adda, de cerca de 2300 a.C., hoje no Museu Britânico. [Foto no Wikimedia Commons](https://commons.wikimedia.org/wiki/File:Ea_(Babilonian)_-_EnKi_(Sumerian).jpg), domínio público.")

A imagem mais conhecida dele está no selo de um escriba chamado Adda. É um pequeno cilindro de pedra verde. Rolado sobre argila úmida, ele deixava a cena inteira, quantas vezes fosse preciso.

![Um pequeno cilindro de pedra verde ao lado da longa faixa de argila sobre a qual foi rolado](images/adda-seal.jpg "O Selo de Adda e o que ele deixa na argila. [Foto de Nic McPhee no Wikimedia Commons](https://commons.wikimedia.org/wiki/File:Adda_Seal_Akkadian_Empire_2300_BC.jpg), [CC BY-SA 2.0](https://creativecommons.org/licenses/by-sa/2.0/), reduzida.")

Na história de Inanna e Enki, a deusa vai embora com os poderes da civilização, que Enki lhe deu quando estava bêbado. É Isimud quem Enki manda atrás do barco dela para pedi-los de volta, e ele precisa dizer isso a ela mais de uma vez.

## Por que uma linguagem tem esse nome

Uma linguagem leva palavras entre dois lados que não se entendem: as pessoas e as máquinas. Esta faz isso em três níveis, de aplicativos até kernels, e um mensageiro que olha para os dois lados combina com ela. "Uma linguagem. Todos os níveis." diz o mesmo em menos palavras.

O selo também combina. Um programa é escrito uma vez e deixa o mesmo resultado cada vez que roda.

Os arquivos terminam em `.izu`, de Izzummi, que é mais curto que o nome sumério dele.

## Para quem vem da AION

Até a versão 0.9, a linguagem se chamava AION, por causa de um deus grego do tempo. Outra linguagem já tinha esse nome. A linguagem em si é a mesma, e três nomes mudam em um projeto:

- Os arquivos terminam em `.izu` em vez de `.aion`.
- `aion.toml` passa a ser `isimud.toml`, e `aion.lock` passa a ser `isimud.lock`.
- As variáveis do sistema começam com `ISIMUD_` em vez de `AION_`.

`aion update` traz a primeira versão com o nome novo, e daí em diante o comando é `isimud`. O compilador diz o que renomear quando encontra um projeto de antes.
