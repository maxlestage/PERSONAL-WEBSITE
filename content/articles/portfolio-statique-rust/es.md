GitHub Pages publica archivos y no ejecuta ningún servidor. Sin embargo, este sitio es una aplicación de [Paquets](/es/proyectos/paquets/), un framework de servidor. Ambos se encuentran durante la generación.

## Pedir las páginas sin abrir un puerto

Paquets ofrece un cliente de pruebas que consulta la aplicación en memoria. El generador lo usa para obtener cada página:

~~~rust
let client = app.test().await;
let response = client.get("/es/").await;
let html = response.text();
~~~

Cada ruta declarada debe responder. Si falta una página obligatoria, la generación se detiene.

## Conservar la política de seguridad

GitHub Pages no permite elegir las cabeceras HTTP. Por eso, la política de seguridad calculada por Paquets se copia en una etiqueta `meta` de cada página.

## Vivir en una subcarpeta

El sitio se publica bajo `/PERSONAL-WEBSITE/`. Todos los enlaces pasan por una misma configuración, y un control verifica que cada dirección interna lleve a un archivo exportado.

## Lo que queda en el navegador

La búsqueda del catálogo y el mapa del ecosistema son islas WebAssembly. El resto del contenido se puede leer sin ellas.
