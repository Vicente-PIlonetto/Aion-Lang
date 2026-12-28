<!-- english: 043724d5e72d -->

# The name

In Sumer, Isimud was the messenger of Enki, the god of wisdom and fresh water. He took the words of Enki to other gods and came back with the answers. The Akkadians called him Usmu, and the Hurrians Izzummi. He is easy to find in old images: he has two faces, one on each side of his head.

![Impression of a seal: a winged goddess, a god rising from a mountain, a god with streams of water and fish, and at the right a god with two faces](images/isimud-enki.jpg "Isimud, at the right, with a face to each side. Before him is Enki, with streams of water and fish. Detail of the Adda Seal, about 2300 BCE, now in the British Museum. [Photo on Wikimedia Commons](https://commons.wikimedia.org/wiki/File:Ea_(Babilonian)_-_EnKi_(Sumerian).jpg), public domain.")

The best known image of him is on the seal of a scribe called Adda. It is a small cylinder of green stone. Rolled over wet clay, it left the whole scene behind, again and again.

![A small cylinder of green stone beside the long strip of clay that it was rolled over](images/adda-seal.jpg "The Adda Seal and what it leaves on clay. [Photo by Nic McPhee on Wikimedia Commons](https://commons.wikimedia.org/wiki/File:Adda_Seal_Akkadian_Empire_2300_BC.jpg), [CC BY-SA 2.0](https://creativecommons.org/licenses/by-sa/2.0/), made smaller.")

In the story of Inanna and Enki, the goddess leaves with the powers of civilization, which Enki gave her while he was drunk. It is Isimud whom Enki sends after her boat to ask for them back, and he has to say it to her more than once.

## Why a language is called that

A language carries words between two sides that do not understand each other: people and machines. This one does it at three levels, from applications down to kernels, and a messenger who looks both ways suits that. "One language. Every level." says the same in fewer words.

The seal suits it too. A program is written once and leaves the same result each time that it runs.

Files end in `.izu`, from Izzummi, which is shorter than his Sumerian name.

## Coming from AION

Until version 0.9 the language was called AION, after a Greek god of time. Another language already had that name. The language itself is the same, and three names in a project change:

- Files end in `.izu` instead of `.aion`.
- `aion.toml` is `isimud.toml`, and `aion.lock` is `isimud.lock`.
- Variables of the system begin with `ISIMUD_` instead of `AION_`.

`aion update` brings the first version with the new name, and the command is `isimud` from then on. The compiler says what to rename when it finds a project of before.
