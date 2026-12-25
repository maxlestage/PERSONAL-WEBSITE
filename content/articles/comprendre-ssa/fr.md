La forme SSA (*static single assignment*) est une façon de représenter un programme dans un compilateur. Elle repose sur une règle : chaque nom est défini une seule fois.

## Une valeur, un nom

Dans un code source, une variable peut changer :

~~~rust
let mut x = 1;
x = x + 2;
let y = x * 3;
~~~

En SSA, chaque affectation crée un nom :

~~~text
x1 = 1
x2 = x1 + 2
y1 = x2 * 3
~~~

Pour savoir d'où vient `x2`, il suffit de trouver son unique définition.

## Quand les chemins se rejoignent

Après une condition, la valeur dépend du chemin suivi. Une fonction φ choisit alors la bonne version.

![Deux branches définissent x1 et x2, puis une fonction phi les réunit dans x3.](ssa.svg)

## Ce que cela simplifie

- **Propager les constantes** : une valeur connue le reste partout où son nom apparaît.
- **Retirer le code mort** : une valeur pure sans utilisation peut disparaître.
- **Éviter les calculs répétés** : deux expressions pures identiques peuvent partager un résultat, si le premier calcul précède toujours le second.

## Le retour au processeur

Un processeur n'a ni fonction φ ni registres illimités. Le compilateur doit donc remplacer les φ par des copies et répartir les valeurs entre registres et mémoire.

La forme SSA est l'un des sujets de [RYVEX](/fr/projets/ryvex/).
