/** Questions d'un visiteur, sur l'accueil (les quatre premières) et /pourquoi. */
export const QUESTIONS: { question: string; reponse: string }[] = [
  {
    question: "Pourquoi ne pas utiliser Python directement ?",
    reponse:
      "Python est un très bon choix : il est plus ancien, plus complet et bien mieux documenté. Feron fait d'autres paris : programmer en français, savoir d'où vient une valeur, annuler une opération ratée, avec un interpréteur qui lui appartient. Il garde l'accès aux bibliothèques de Python.",
  },
  {
    question: "Ce que j'apprends me servira-t-il ailleurs ?",
    reponse:
      "Oui. Les variables, les boucles, les fonctions, les classes et l'indentation fonctionnent comme en Python. Pour y passer, il reste surtout des mots à remplacer : si devient if, tant que devient while.",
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
      "Oui, à condition d'accepter un langage jeune. Modules, classes, erreurs et bibliothèques sont là, mais la syntaxe peut encore changer avant la version 1. Pour un service critique, attendez cette version.",
  },
  {
    question: "Feron est-il plus rapide que Python ?",
    reponse:
      "Parfois. Dans nos mesures, il démarre plus vite et passe devant sur une longue boucle, mais Python l'emporte sur les appels de fonction et les textes. La page Mesures de la documentation donne les chiffres et la méthode.",
  },
  {
    question: "Un collègue qui ne parle pas français peut-il m'aider ?",
    reponse:
      "Il devra apprendre une vingtaine de mots-clés, comme un francophone le fait avec Python. Pour une équipe internationale, l'anglais reste le choix raisonnable.",
  },
  {
    question: "Combien coûte Feron ?",
    reponse: "Rien. Le code est public, sous licence MIT : vous pouvez l'utiliser, le modifier et le redistribuer.",
  },
];
