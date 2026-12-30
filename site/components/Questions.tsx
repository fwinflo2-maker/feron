/** Questions d'un visiteur, sur l'accueil (les quatre premières) et /pourquoi. */
export const QUESTIONS: { question: string; reponse: string }[] = [
  {
    question: "Pourquoi ne pas utiliser Python directement ?",
    reponse:
      "Parce que Feron fait en un mot ce qu'il faudrait écrire en Python : justifier une valeur, tenir une formule à jour, annuler une opération ratée. Le tout en français, erreurs comprises. Et les bibliothèques de Python restent à votre portée.",
  },
  {
    question: "Ce que j'apprends me servira-t-il ailleurs ?",
    reponse:
      "Oui. Variables, conditions, boucles, fonctions et classes existent dans la plupart des langages. Vous aurez les idées ; il restera les mots et les habitudes de chacun.",
  },
  {
    question: "Faut-il installer Python ?",
    reponse:
      "Non. Les versions à télécharger contiennent Python, prêt à importer des bibliothèques. Il n'est lancé que si un programme en a besoin. Si vous compilez Feron vous-même, il faut Python 3.9 ou plus récent.",
  },
  {
    question: "Mon code est-il envoyé quelque part ?",
    reponse:
      "Non. Les consoles de ce site exécutent votre programme dans votre navigateur. Le bouton Partager place le code dans l'adresse du lien ; c'est vous qui décidez à qui l'envoyer.",
  },
  {
    question: "Peut-on écrire un vrai projet avec Feron ?",
    reponse:
      "Oui. Modules, classes, tests, débogueur, paquets et bibliothèques sont là, avec un éditeur prêt à l'emploi sous Windows. Des mots peuvent encore changer avant la version 1 : pour une activité critique, ne changez de version qu'après avoir relancé vos tests.",
  },
  {
    question: "Feron est-il plus rapide que Python ?",
    reponse:
      "Cela dépend du programme. Dans nos mesures sur vingt-six programmes, Feron passe devant pour onze, surtout au démarrage, dans les boucles et sur les nombres premiers ; Python reste devant pour huit, surtout pour les appels de fonction, les objets et les listes. La page Mesures donne tous les chiffres et la méthode.",
  },
  {
    question: "Un collègue qui ne parle pas français peut-il m'aider ?",
    reponse:
      "Oui. Il apprendra les mots-clés, comme un francophone le fait avec un langage en anglais. La structure du programme, elle, lui sera familière.",
  },
  {
    question: "Combien coûte Feron ?",
    reponse: "Rien. Le code est public, sous licence MIT : vous pouvez l'utiliser, le modifier et le redistribuer.",
  },
];
