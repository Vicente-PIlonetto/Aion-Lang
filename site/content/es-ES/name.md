<!-- english: 35ebb5058fc4 -->

# El nombre

En Sumeria, Isimud era el mensajero de Enki, el dios de la sabiduría y del agua dulce. Llevaba las palabras de Enki a los otros dioses y volvía con las respuestas. Los acadios lo llamaban Usmu, y los hurritas, Izzummi. Es fácil encontrarlo en las imágenes antiguas: tiene dos caras, una a cada lado de la cabeza.

![Impresión de un sello: una diosa alada, un dios que sale de una montaña, un dios con corrientes de agua y peces y, a la derecha, un dios con dos caras](images/isimud-enki.jpg "Isimud, a la derecha, con una cara hacia cada lado. Delante de él está Enki, con corrientes de agua y peces. Detalle del Sello de Adda, de hacia 2300 a. C., hoy en el Museo Británico. [Foto en Wikimedia Commons](https://commons.wikimedia.org/wiki/File:Ea_(Babilonian)_-_EnKi_(Sumerian).jpg), dominio público.")

La imagen más conocida de él está en el sello de un escriba llamado Adda. Es un pequeño cilindro de piedra verde. Al rodar sobre arcilla húmeda, dejaba la escena entera, tantas veces como hiciera falta.

![Un pequeño cilindro de piedra verde junto a la larga tira de arcilla sobre la que rodó](images/adda-seal.jpg "El Sello de Adda y lo que deja en la arcilla. [Foto de Nic McPhee en Wikimedia Commons](https://commons.wikimedia.org/wiki/File:Adda_Seal_Akkadian_Empire_2300_BC.jpg), [CC BY-SA 2.0](https://creativecommons.org/licenses/by-sa/2.0/), reducida.")

En la historia de Inanna y Enki, la diosa se marcha con los poderes de la civilización, que Enki le dio cuando estaba borracho. Es Isimud a quien Enki envía tras su barco para pedir que los devuelva, y tiene que decírselo más de una vez.

## Por qué un lenguaje se llama así

Un lenguaje lleva palabras entre dos lados que no se entienden: las personas y las máquinas. Este lo hace en tres niveles, desde aplicaciones hasta kernels, y un mensajero que mira hacia los dos lados le va bien. "Un lenguaje. Todos los niveles." dice lo mismo en menos palabras.

El sello también le va bien. Un programa se escribe una vez y deja el mismo resultado cada vez que se ejecuta.

Los archivos terminan en `.izu`, de Izzummi, que es más corto que su nombre sumerio.

## Si vienes de AION

Hasta la versión 0.9, el lenguaje se llamaba AION, por un dios griego del tiempo. Otro lenguaje ya tenía ese nombre. El lenguaje en sí es el mismo, y tres nombres cambian en un proyecto:

- Los archivos terminan en `.izu` en vez de `.aion`.
- `aion.toml` pasa a ser `isimud.toml`, y `aion.lock` pasa a ser `isimud.lock`.
- Las variables del sistema empiezan con `ISIMUD_` en vez de `AION_`.

`aion update` trae la primera versión con el nombre nuevo, y desde entonces el comando es `isimud`. El compilador dice qué renombrar cuando encuentra un proyecto de antes.
