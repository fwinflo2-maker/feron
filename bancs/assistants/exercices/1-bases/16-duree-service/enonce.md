# La durée d'un service

Écrivez la fonction `durée_service(début, fin)`. Les deux heures sont des textes comme `"8h05"` ou `"22h30"` :
les heures sans zéro devant, puis `h`, puis toujours deux chiffres de minutes.

La fonction rend la durée du service, écrite de la même façon. Une fin plus petite que le début tombe le
lendemain. Si les deux heures sont égales, la durée est `"0h00"`.

Exemples : `durée_service("8h05", "12h00")` donne `"3h55"` ; `durée_service("22h30", "6h05")` donne `"7h35"`.
