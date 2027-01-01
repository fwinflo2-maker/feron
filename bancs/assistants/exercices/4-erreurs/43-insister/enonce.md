# Insister

Écrivez la fonction `insister(action, essais)`. `action` est une fonction sans paramètre, qui échoue parfois ; `essais` est un
entier plus grand que zéro.

La fonction appelle `action` jusqu'à ce qu'elle réussisse, `essais` fois au plus, et rend son résultat. Si le dernier essai
échoue aussi, l'erreur de ce dernier essai sort de `insister`, avec sa classe et son message. Après une réussite, `action` n'est
plus appelée.
