// What the extension says, in each language. Knows nothing about the editor, so that Node
// alone can test it. The texts of package.json are in package.nls.*.json instead, which the
// editor reads by itself.
"use strict";

const SITE = "https://vicente-pilonetto.github.io/Isimud/";

const MESSAGES = {
  en: {
    install: "How to install",
    installPage: `${SITE}install.html`,
    noCompiler: "The isimud compiler was not found, so errors cannot be shown.",
    wrongPath: 'There is no isimud compiler at "{0}". Check the setting isimud.path.',
    tooOld: "This isimud compiler is too old for the extension. Run: isimud update",
    ended: "The Isimud language server ended: {0}",
    whichLevel: "To which level?",
    high: "Python-like, with types only where you want them",
    medium: "Between the two, with braces and types that are found",
    low: "Close to the machine, with pointers and written types",
    notConverted: "{0} was not changed: it has something that the other level does not.",
    showWhy: "Show why",
  },
  "pt-BR": {
    install: "Como instalar",
    installPage: `${SITE}pt-BR/install.html`,
    noCompiler: "O compilador isimud não foi encontrado, então os erros não podem ser mostrados.",
    wrongPath: 'Não há um compilador isimud em "{0}". Confira a configuração isimud.path.',
    tooOld: "Este compilador isimud é antigo demais para a extensão. Execute: isimud update",
    ended: "O servidor de linguagem do Isimud parou: {0}",
    whichLevel: "Para qual nível?",
    high: "Parecido com Python, com tipos só onde você quiser",
    medium: "Entre os dois, com chaves e tipos descobertos",
    low: "Perto da máquina, com ponteiros e tipos escritos",
    notConverted: "{0} não mudou: ele tem algo que o outro nível não tem.",
    showWhy: "Mostrar o motivo",
  },
  "es-ES": {
    install: "Cómo instalar",
    installPage: `${SITE}es-ES/install.html`,
    noCompiler: "No se encontró el compilador isimud, así que no se pueden mostrar los errores.",
    wrongPath: 'No hay ningún compilador isimud en "{0}". Comprueba el ajuste isimud.path.',
    tooOld: "Este compilador isimud es demasiado antiguo para la extensión. Ejecuta: isimud update",
    ended: "El servidor de lenguaje de Isimud terminó: {0}",
    whichLevel: "¿A qué nivel?",
    high: "Parecido a Python, con tipos solo donde quieras",
    medium: "Entre los dos, con llaves y tipos deducidos",
    low: "Cerca de la máquina, con punteros y tipos escritos",
    notConverted: "{0} no cambió: tiene algo que el otro nivel no tiene.",
    showWhy: "Mostrar el motivo",
  },
};

/// The language to speak: the one chosen in the settings, or the one of the editor.
function languageFor(chosen, editor) {
  if (MESSAGES[chosen]) {
    return chosen;
  }
  const start = editor.toLowerCase().split("-")[0];
  return Object.keys(MESSAGES).find((language) => language.split("-")[0] === start) || "en";
}

/// A message, with `{0}` replaced by `value`.
function message(language, name, value = "") {
  return MESSAGES[language][name].replace("{0}", () => value);
}

module.exports = { MESSAGES, languageFor, message };
