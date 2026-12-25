La forma SSA (*static single assignment*) es una manera de representar un programa dentro de un compilador. Se basa en una regla: cada nombre se define una sola vez.

## Un valor, un nombre

En el código fuente, una variable puede cambiar:

~~~rust
let mut x = 1;
x = x + 2;
let y = x * 3;
~~~

En SSA, cada asignación crea un nombre:

~~~text
x1 = 1
x2 = x1 + 2
y1 = x2 * 3
~~~

Para saber de dónde viene `x2`, basta con encontrar su única definición.

## Cuando los caminos se unen

Después de una condición, el valor depende del camino seguido. Una función φ elige entonces la versión correcta.

![Dos ramas definen x1 y x2, y una función phi las reúne en x3.](ssa.svg)

## Lo que simplifica

- **Propagar constantes**: un valor conocido lo sigue siendo allí donde aparece su nombre.
- **Eliminar código muerto**: un valor puro que nadie usa puede desaparecer.
- **Evitar cálculos repetidos**: dos expresiones puras idénticas pueden compartir un resultado, si el primer cálculo siempre precede al segundo.

## De vuelta al procesador

Un procesador no tiene funciones φ ni registros ilimitados. El compilador debe sustituir las φ por copias y repartir los valores entre registros y memoria.

La forma SSA es uno de los temas de [RYVEX](/es/proyectos/ryvex/).
