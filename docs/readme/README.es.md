<!-- Made by `cargo run -p dardo-readme`. The words are in docs/readme/texts, one file for each language, and what stands where is in docs/readme/page.md. -->

<p align="center"><a href="../../README.md">English</a> &nbsp; <b>Español</b> &nbsp; <a href="../../docs/readme/README.fr.md">Français</a> &nbsp; <a href="../../docs/readme/README.de.md">Deutsch</a> &nbsp; <a href="../../docs/readme/README.it.md">Italiano</a> &nbsp; <a href="../../docs/readme/README.pt.md">Português</a> &nbsp; <a href="../../docs/readme/README.ja.md">日本語</a> &nbsp; <a href="../../docs/readme/README.ko.md">한국어</a> &nbsp; <a href="../../docs/readme/README.zh.md">简体中文</a></p>

<p align="center"><picture><source media="(prefers-color-scheme: dark)" srcset="../../assets/readme/es/logo-dark.webp"><img src="../../assets/readme/es/logo-light.webp" alt="Dardo" width="256"></picture></p>

<h1 align="center">Cómo usar tu Mac<br>con las dos manos en una taza de café</h1>

<p align="center">Dile a tu Mac lo que tiene que hacer. Mira la pantalla, hace clic, escribe y comprueba que ha funcionado.</p>

<p align="center">
  <a href="../../docs/REFERENCE.md#development"><img src="https://img.shields.io/badge/tests-4%2C400%2B%20passing-2ea44f" alt="Más de 4.400 pruebas, todas en verde"></a>
  <a href="https://github.com/manurueda/dardo/releases/latest"><img src="https://img.shields.io/github/v/release/manurueda/dardo?label=version&color=3f6bff" alt="La última versión"></a>
  <a href="https://github.com/manurueda/dardo/stargazers"><img src="https://img.shields.io/github/stars/manurueda/dardo?style=flat&color=3f6bff" alt="Estrellas"></a>
  <a href="#install"><img src="https://img.shields.io/badge/macOS-14%2B%2C%20Apple%20silicon-555" alt="Para macOS 14 o posterior, con Apple silicon"></a>
  <a href="#install"><img src="https://img.shields.io/badge/notarized-by%20Apple-555" alt="Notarizado por Apple"></a>
  <a href="../../ARCHITECTURE.md"><img src="https://img.shields.io/badge/written%20in-Rust-555" alt="Escrito en Rust"></a>
  <a href="../../LICENSE"><img src="https://img.shields.io/github/license/manurueda/dardo?label=licence&color=555" alt="Licencia MIT"></a>
  <a href="https://www.opensourcealternatives.to"><img src="https://www.opensourcealternatives.to/badge-osa.svg" alt="As seen on Open Source Alternatives" height="20"></a>
</p>

<p align="center">
  <picture>
    <source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="../../assets/list-dark.png">
    <source media="(prefers-reduced-motion: reduce)" srcset="../../assets/list-light.png">
    <source media="(prefers-color-scheme: dark)" srcset="../../assets/list-dark.webp">
    <img src="../../assets/list-light.webp" alt="Dardo hace cuatro cosas que le han pedido de una vez. Salen en una lista arriba a la derecha de la pantalla, y lo que ya está hecho queda tachado" width="830">
  </picture>
  <br><sub>Esto es un dibujo. El vídeo, en una sola toma y con reloj, viene después.</sub>
</p>

Dardo es un agente de código abierto para tu ordenador al que le hablas. Te oye con un modelo de voz en tu propio Mac, y piensa con el plan de Claude o de ChatGPT que ya tienes, o con un modelo tuyo.

Dardo empezó siendo [Freefall, de Walid Boulanouar](https://github.com/walidboulanouar/freefall), y es una reescritura independiente en Rust: un solo programa de 44 MB en lugar de una app en Swift con un programa en Python al lado. [En qué se diferencia](../../DIFFERENCES.md).

<p align="center"><b><a href="https://github.com/manurueda/dardo/releases/latest/download/Dardo-for-Mac.zip">Descargar para Mac</a></b>, o <a href="#let-claude-install-it">deja que lo instale Claude</a>.</p>

<p align="center"><picture><source media="(prefers-color-scheme: dark)" srcset="../../assets/readme/es/how-dark.webp"><img src="../../assets/readme/es/how-light.webp" alt="Lo dices, mira y lo hace" width="830"></picture></p>

## Qué le puedes decir

<table>
<tr><th></th><th align="left">Tú dices</th><th align="left">Dardo</th></tr>
<tr><td rowspan="4">⚡ <b>Al instante</b></td><td>«Abre Notas»</td><td>Abre Notas</td></tr>
<tr><td>«Baja»</td><td>Mueve la página</td></tr>
<tr><td>«Dos»</td><td>Va a la segunda pestaña de tu terminal</td></tr>
<tr><td>«Pulsa Guardar»</td><td>Pulsa el botón que se llama así</td></tr>
<tr><td rowspan="2">✍️ <b>Escribir</b></td><td>«Escribe que llego tarde y envíalo»</td><td>Lo escribe donde estés y lo envía</td></tr>
<tr><td>«Dile a Ana que el jueves a las dos me viene bien»</td><td>Busca su correo y le contesta</td></tr>
<tr><td rowspan="2">🔎 <b>Encontrar</b></td><td>«¿Cuándo como con Marta?»</td><td>Mira en tu calendario y te lo dice</td></tr>
<tr><td>«Enséñame dónde está el reloj»</td><td>Lo señala, sin hacer clic en nada</td></tr>
<tr><td rowspan="2">📋 <b>Tareas largas</b></td><td>«Busca un tren, ponlo en mi calendario y avisa a Marta»</td><td>Hace una cosa detrás de otra y las va tachando de una lista</td></tr>
<tr><td>«Haz lo que pone en esta página»</td><td>Lee antes todos los pasos, y tacha cada uno cuando ha visto que ha salido bien</td></tr>
<tr><td rowspan="2">⏳ <b>Vigilar</b></td><td>«Avísame cuando termine la segunda pestaña»</td><td>Vigila esa pestaña de tu terminal, y te dice cuándo Claude Code o Codex ha terminado o te pregunta algo</td></tr>
<tr><td>«Cuando termine, dile que ejecute los tests»</td><td>Lo escribe ahí una vez y lo envía</td></tr>
<tr><td rowspan="2">📌 <b>Guardar</b></td><td>«Apunta comprar leche»</td><td>Lo apunta. Tu lista se queda en pequeño en una esquina de la pantalla</td></tr>
<tr><td>«Recuerda que uso Safari»</td><td>Desde entonces lo tiene en cuenta</td></tr>
<tr><td>💳 <b>Pagar</b></td><td>«Paga la factura del agua»</td><td>Va allí, te dice lo que cuesta y espera a que digas «sí, paga»</td></tr>
<tr><td rowspan="2">✋ <b>Parar</b></td><td>«Cancela»</td><td>Para</td></tr>
<tr><td>Esc, dos veces</td><td>Lo para todo, en menos de 50 milisegundos</td></tr>
</table>

Entiende 14 idiomas. «Abre Notas», «baja» y «pulsa Guardar» van al instante en todos ellos. [Todo lo que entiende](../../docs/REFERENCE.md#what-you-can-say) (en inglés).

Hola:

Dos días. Eso es lo que me duraron los créditos cuando usé Skydive.

Dardo no tiene créditos. Y puedes leer cada línea de su código antes de dejar que se acerque a tu ratón.

Esto es lo que te llevas.

<div align="center">

<picture><source media="(prefers-color-scheme: dark)" srcset="../../assets/readme/es/list-dark.webp"><img src="../../assets/readme/es/list-light.webp" alt="Pídele tres cosas. Hace las tres." width="830"></picture>

Salen en una lista y se van tachando. Dile otra mientras trabaja y se añade a las demás. Si lo paras, con «sigue» lo retoma donde estaba.

<picture><source media="(prefers-color-scheme: dark)" srcset="../../assets/readme/es/write-dark.webp"><img src="../../assets/readme/es/write-light.webp" alt="Tú hablas. Él escribe." width="410"></picture> <picture><source media="(prefers-color-scheme: dark)" srcset="../../assets/readme/es/mouse-dark.webp"><img src="../../assets/readme/es/mouse-light.webp" alt="Trabaja. El ratón es tuyo." width="410"></picture>

En cualquier app, donde tengas el cursor. Después di «envíalo».<br>Activa **Trabajar detrás de mis ventanas** y sigue con lo que estabas haciendo.

<picture><source media="(prefers-color-scheme: dark)" srcset="../../assets/readme/es/cancel-dark.webp"><img src="../../assets/readme/es/cancel-light.webp" alt="Tres segundos para cambiar de idea." width="830"></picture>

Antes de enviar, borrar o cerrar algo que no has pedido, te avisa. Basta con decir «cancela». En los ajustes eliges: de uno a diez segundos, que te pregunte cada vez, o que no espere nada.

<picture><source media="(prefers-color-scheme: dark)" srcset="../../assets/readme/es/pay-dark.webp"><img src="../../assets/readme/es/pay-light.webp" alt="No gasta ni un céntimo que no hayas mencionado." width="830"></picture>

Te dice lo que cuesta y a quién va, y espera. Solo paga si dices «sí, paga», porque un «sí» a secas podría ser para otra persona de la habitación. ¿Te sobra la pregunta? Activa **Pagar** en los ajustes, y lo que le hayas pedido comprar sale a los tres segundos. Si no sabe si un pago ha salido bien, pregunta antes de volver a pagar.

<picture><source media="(prefers-color-scheme: dark)" srcset="../../assets/readme/es/word-dark.webp"><img src="../../assets/readme/es/word-light.webp" alt="Basta una palabra." width="410"></picture> <picture><source media="(prefers-color-scheme: dark)" srcset="../../assets/readme/es/where-dark.webp"><img src="../../assets/readme/es/where-light.webp" alt="¿No lo encuentras? Te lo señala." width="410"></picture>

Dile «cuando diga correo, abre mi correo». Desde entonces basta con «correo». Una palabra también puede valer por cinco cosas seguidas.<br>Pregúntale dónde está algo. Lo rodea con un círculo y no hace clic en nada.

<picture><source media="(prefers-color-scheme: dark)" srcset="../../assets/readme/es/home-dark.webp"><img src="../../assets/readme/es/home-light.webp" alt="Tu voz se queda en tu Mac." width="830"></picture>

Un modelo en tu Mac la convierte en texto. A Claude le llegan las palabras, y una imagen de la pantalla cuando la necesita. En la app que tienes delante, los campos de contraseñas, tarjetas y códigos van tapados en negro.

### El resto cabe en un panel pequeño

<picture><source media="(prefers-color-scheme: dark)" srcset="../../assets/box-dark.png"><img src="../../assets/box-light.png" alt="Su panel: cómo está, con las teclas y el interruptor que lo silencian, lo último que le han pedido, el interruptor para trabajar detrás de las ventanas, los tokens de hoy, los ajustes y salir" width="460"></picture>

Haz clic en la flecha de la barra de menús. Ves lo último que le has pedido, qué ha salido mal y cuánto ha gastado hoy. El interruptor de arriba lo silencia, y Control dos veces también. Lo que está haciendo sigue.

<picture><source media="(prefers-color-scheme: dark)" srcset="../../assets/readme/es/window-dark.webp"><img src="../../assets/readme/es/window-light.webp" alt="Su ventana, abierta en lo que le puedes decir: a la izquierda una lista de páginas, y a la derecha las frases, con lo que hace cada una y un botón para probarla" width="830"></picture>

Se abre con **Ajustes**, en el panel. Ahí está lo que puedes decirle, y muchas frases tienen un botón para probarlas. También están tus palabras, tus atajos, lo que trajo cada versión y todo lo que le has pedido, paso a paso.

</div>

<a id="compare"></a>

## Dardo, Skydive y los demás

<p align="center"><picture><source media="(prefers-color-scheme: dark)" srcset="../../assets/readme/es/hours-dark.webp"><img src="../../assets/readme/es/hours-light.webp" alt="Cuántas horas a la semana te puede escuchar cada uno. Dardo: las 168. Skydive: 25 con el plan de 500 dólares al mes, 10 con el de 200 y 5 con el de 100" width="830"></picture></p>

<table>
<tr><th></th><th>Dardo</th><th>Skydive</th><th>Freefall</th><th>Opensky</th><th>DeskDive</th></tr>
<tr><td>💸 Gratis</td><td align="center">✅</td><td align="center">❌<br>$100+</td><td align="center">✅</td><td align="center">✅</td><td align="center">✅</td></tr>
<tr><td>🧠 Piensa con un plan que quizá ya tengas</td><td align="center">✅<br>Claude</td><td align="center">✅<br>ChatGPT Pro</td><td align="center">✅<br>ChatGPT</td><td align="center">✅<br>ChatGPT</td><td align="center">✅<br>Claude, ChatGPT</td></tr>
<tr><td>🎙️ Tu voz no sale de tu ordenador</td><td align="center">✅</td><td align="center">❌</td><td align="center">🟡</td><td align="center">✅</td><td align="center">🟡</td></tr>
<tr><td>👐 Sin mantener ninguna tecla</td><td align="center">✅</td><td align="center">✅</td><td align="center">🟡</td><td align="center">🟡</td><td align="center">🟡</td></tr>
<tr><td>🖱️ Sigues usando el ratón mientras trabaja</td><td align="center">✅</td><td align="center">🟡</td><td align="center">✅</td><td align="center">✅</td><td align="center">❌</td></tr>
<tr><td>🖼️ Envía imágenes, no un vídeo en directo</td><td align="center">✅</td><td align="center">❌</td><td align="center">🟡</td><td align="center">✅</td><td align="center">✅</td></tr>
<tr><td>🍎 Revisado por Apple</td><td align="center">✅</td><td align="center">✅</td><td align="center">❌</td><td align="center">✅</td><td align="center">❌</td></tr>
<tr><td>🔓 Código abierto</td><td align="center">✅</td><td align="center">❌</td><td align="center">✅</td><td align="center">✅</td><td align="center">✅</td></tr>
<tr><td>🇪🇺 Disponible en Europa</td><td align="center">✅</td><td align="center">🟡</td><td align="center">✅</td><td align="center">✅</td><td align="center">✅</td></tr>
<tr><td>⌨️ También puedes escribirle</td><td align="center">❌</td><td align="center">✅</td><td align="center">✅</td><td align="center">✅</td><td align="center">✅</td></tr>
<tr><td>🪟 Windows</td><td align="center">🟡</td><td align="center">✅</td><td align="center">🟡</td><td align="center">✅</td><td align="center">✅</td></tr>
<tr><td>🎮 Sirve para juegos y vídeos</td><td align="center">❌</td><td align="center">✅</td><td align="center">🟡</td><td align="center">🟡</td><td align="center">🟡</td></tr>
</table>

✅ sí &nbsp; 🟡 en parte, o si lo configuras tú &nbsp; ❌ no

**Elige Skydive** si lo quieres para juegos y vídeos.

**Elige Dardo** si quieres hablar con tu Mac todo el día sin mirar un contador, o si tu voz tiene que quedarse en casa.

<sub>Lo que le pides a Dardo cuenta para los límites de tu plan de Claude. Escuchar no cuenta. Los datos salen de las páginas de cada proyecto, tal como estaban el 24 de diciembre de 2026: <a href="https://openai.com/index/meet-skydive/">Skydive</a> y <a href="https://help.openai.com/en/articles/20001745-using-skydive-on-your-mac">su ayuda</a>, <a href="https://github.com/walidboulanouar/freefall">Freefall</a> 0.3.1, <a href="https://github.com/saadkamal/opensky">Opensky</a> 0.9.12 y <a href="https://github.com/lymvista/DeskDive">DeskDive</a> 0.4.2.</sub>

## Qué lleva dentro

| | |
|---|---|
| 🎙️ **Oye** | Cohere Transcribe Nano, en tu Mac. Una frase le lleva 58 ms |
| 🧠 **Piensa** | Claude Sonnet 5.6, a través de tu propio Claude Code. Escribe el camino entero de una vez, una línea por paso |
| 👀 **Ve** | Una imagen de la pantalla, y lo que macOS dice que hay en ella |
| 🖱️ **Actúa** | Clics y teclas de verdad. Un clic tarda 2 ms |
| 🔁 **Comprueba** | Un paso cuenta como hecho cuando la app lo muestra: el texto está en su campo, la pestaña se ha cerrado |
| 🦀 **Es** | Un programa en Rust, de 44 MB. Sin servidor, sin cuenta y sin puertos abiertos |

[ARCHITECTURE.md](../../ARCHITECTURE.md) (en inglés) sigue una petición por todo ese camino, milisegundo a milisegundo.

## ¿Es rápido?

<p align="center"><picture><source media="(prefers-color-scheme: dark)" srcset="../../assets/readme/es/speed-dark.webp"><img src="../../assets/readme/es/speed-light.webp" alt="Dardo al lado del código en Python del que salió. Primera acción de una tarea escrita: 0,97 segundos frente a 1,32. Primera acción de una tarea hablada: 1,9 frente a 1,8. Empieza a escuchar: 22 milisegundos frente a 119. Tareas habladas bien hechas: 27 de 30 frente a 25. Preguntas en 24 tareas: 8 frente a 28. Memoria con el modelo de voz: 597 megabytes frente a 648" width="830"></picture></p>

«Abre Notas», «baja» y otras cosas pequeñas no necesitan a Claude: pasan en menos de medio segundo desde tu última palabra. Para lo demás Claude tiene que pensar, y eso es lo que enseña la gráfica.

Las barras grises son el código en Python de Freefall del que salió Dardo, con el mismo Claude y las mismas tareas. [BENCHMARKS.md](../../BENCHMARKS.md) (en inglés) cuenta cómo se midió, y qué no se ha medido.

### ¿Y un encargo entero?

<p align="center"><picture><source media="(prefers-color-scheme: dark)" srcset="../../assets/readme/es/jobs-dark.webp"><img src="../../assets/readme/es/jobs-light.webp" alt="Cuánto tardan encargos enteros, desde la última palabra hasta que Dardo dice que está hecho. Baja: 0,4 segundos. Dile a Ana que llego diez minutos tarde: 1,5. ¿Dónde cambio aquí la dirección?: 1,5. Mete en el carrito el más barato que llegue mañana: 1,7. Resuélveme este sudoku: 9,3. Pon en el calendario la reunión que dice Laura: 11,5. Compra el descafeinado más barato, una bolsa, y págalo: 12,1. Escribe a los cuatro creadores de aquí que hablan de IA: 14,6" width="830"></picture></p>

Desde tu última palabra hasta que dice que está hecho. Pagó como lo hace con **Pagar** activado: ahí dentro están los tres segundos en los que aún puedes decir «cancela». También hay cuatro mensajes, cada uno sobre lo que esa persona había publicado. Las dijo una voz de ordenador, en inglés y en páginas nuestras, así que nadie recibió nada y no se pagó nada.

### ¿Y al lado de otro?

<p align="center"><picture><source media="(prefers-color-scheme: dark)" srcset="../../assets/readme/es/race-dark.webp"><img src="../../assets/readme/es/race-light.webp" alt="Dardo y Glide con las mismas 14 órdenes pequeñas en el mismo Mac, tres veces cada una. Bien hechas: Dardo 42 de 42, Glide 20 de 42. En una ventana del Mac, Glide es más rápido en lo que sabe hacer, 0,03 segundos por un clic frente a 0,3 de Dardo. En una página web solo le salieron siempre el desplazamiento y el texto" width="830"></picture></p>

[Glide](https://github.com/wrong-nebula/glide) es otro agente abierto para el Mac. Los dos recibieron las mismas 14 órdenes pequeñas en el mismo Mac, tres veces cada una. Un punto lleno es un intento que salió bien, y el número es lo que tardó.

Donde Glide no necesita un modelo es más rápido que Dardo: 0,03 segundos por un clic, y Dardo tarda 0,3. Lo que sí necesita uno se lo deja al modelo pequeño del Mac, y ese casi siempre se perdió. En Chrome, dos de sus tres clics en un botón no llegaron, y dijo que lo había pulsado. Dardo mira la página para ver si ha funcionado.

Las órdenes llegaron escritas, en inglés, así que el tiempo de oírlas no cuenta aquí. Glide corría tal como viene. También se le puede dar un modelo más grande, y eso aún no lo hemos medido. Lo medimos nosotros el 24 de diciembre de 2026, y [BENCHMARKS.md](../../BENCHMARKS.md) (en inglés) cuenta cómo.

## Y ahora, lo malo

**Se equivoca, y se equivoca con tu ratón.** En nuestra propia prueba hizo bien 27 de 30 tareas habladas. Las otras tres, no.

**Necesita un plan de pago de Claude.** Lo que le pides cuenta para los límites de ese plan. [Otros modelos](#models) también funcionan, con menos de lo que has visto arriba.

**Solo le puedes hablar.** No hay dónde escribirle.

## Qué hacer ahora

1. [Descarga Dardo](https://github.com/manurueda/dardo/releases/latest/download/Dardo-for-Mac.zip) y arrástralo a Aplicaciones.
2. Ábrelo y haz clic en **Permitir**. macOS te pregunta si puede oírte, hacer clic y escribir por ti, y ver tu pantalla.
3. Espera a que lleguen sus oídos, un modelo de voz de 481 MB. Después di «abre Notas».

Si no te gusta, haz clic en **Salir** en su panel y arrastra Dardo a la papelera. [Una línea en la Terminal](#remove-it) borra el resto.

Manu

P. D.: Aprende a frenar antes que nada. Deja la taza y pulsa Esc dos veces. Lo que Dardo esté haciendo se para en menos de 50 milisegundos. Nadie debería prestar su ratón sin saber eso.

---

<a id="install"></a>

## Instalarlo

Necesitas un Mac con Apple silicon, macOS 14 o posterior y un plan de pago de Claude: Pro o superior.

- **La primera vez que lo abres,** macOS dice que viene de internet y que Apple no ha encontrado nada malo en él. Haz clic en **Abrir**.
- **Cuando macOS te ofrezca «Salir y volver a abrir»,** acéptalo. Dardo vuelve solo.
- **¿Aún no tienes Claude Code?** La primera página lo trae de Anthropic, y tú inicias sesión en tu plan desde el navegador.
- **En macOS 27.3 o posterior,** cuando pida permiso para hacer clic y escribir, elige la opción que en inglés se llama **Override System Protections**. Con **Choose Apps**, lo que Dardo escribe puede perderse.

A partir de ahí se actualiza solo. Si algo no funciona, esto dice qué falta:

```sh
/Applications/Dardo.app/Contents/MacOS/Dardo doctor
```

<a id="let-claude-install-it"></a>

### Deja que lo instale Claude

Pega esto en Claude Code, o en cualquier agente que tenga una terminal en tu Mac:

```text
Install Dardo on this Mac. Follow the "Steps for an agent" in
https://raw.githubusercontent.com/manurueda/dardo/main/README.md
and tell me what only I can do.
```

<details>
<summary>Lo que lee el agente (en inglés)</summary>

#### Steps for an agent

Go through them in order, and stop where one fails.

1. **See that the Mac fits.** `uname -m` says `arm64`, and
   `sw_vers -productVersion` says 14 or later. If `/Applications/Dardo.app` is
   there already, go on with step 4: it keeps itself up to date.
2. **Get it, and check who signed it.** Go on only if the last line is
   `signed by its author, checked by Apple`.

   ```sh
   dir=$(mktemp -d)
   curl -fsSL -o "$dir/Dardo.zip" https://github.com/manurueda/dardo/releases/latest/download/Dardo-for-Mac.zip
   ditto -x -k "$dir/Dardo.zip" "$dir"
   codesign --verify --strict -R='identifier "io.github.manurueda.dardo" and anchor apple generic and certificate leaf[subject.OU] = E7DSAREY76 and notarized' "$dir/Dardo.app" && echo "signed by its author, checked by Apple"
   ```

3. **Put it in its place.** `mv "$dir/Dardo.app" /Applications/`
4. **See that Claude Code is there.** `claude auth status` says whether somebody
   is signed in. Without Claude Code, install it with
   `curl -fsSL https://claude.ai/install.sh | bash`. If nobody is signed in, ask the
   user to run `claude auth login`: only they can sign in, in their browser.
5. **Open it.** `open /Applications/Dardo.app`
6. **Tell the user what is theirs to do.** On the first page they click **Allow**,
   and say yes each time macOS asks: Microphone, Accessibility, and Screen &
   System Audio Recording. Since macOS 27.3 Accessibility is called System & App
   Protection Override, and there they choose **Override System Protections**. When
   macOS offers **Quit & Reopen**, they take it. Never try to give these permissions
   for them.
7. **Check it.** `/Applications/Dardo.app/Contents/MacOS/Dardo doctor` says
   what is ready and what is missing.

When it is ready, the user says "open Notes", and Notes opens.

</details>

<a id="remove-it"></a>

### Quitarlo

1. Si activaste **Abrir al iniciar sesión** en sus ajustes, desactívalo.
2. Haz clic en **Salir** en su panel y arrastra Dardo de Aplicaciones a la papelera.
3. macOS sigue teniendo su nombre en Ajustes del Sistema > Privacidad y seguridad, en las listas del micrófono, de hacer clic y escribir, y de la pantalla. Quítalo de ahí o desactívalo.
4. Borra lo que guardó con la línea de abajo. En la primera carpeta están sus ajustes, su memoria y el modelo de voz; en la segunda, el registro, si lo tenías activado; y en la tercera, lo que escribiste en `config.toml`.

```sh
rm -rf ~/Library/Application\ Support/Dardo ~/.dardo ~/.config/dardo
```

Si añadiste Dardo a Claude Code, `claude mcp remove dardo --scope user` lo quita. Claude Code se queda, también si lo instaló Dardo. Anthropic explica [cómo quitarlo](https://code.claude.com/docs/en/setup#uninstall-claude-code).

<a id="models"></a>

## Modelos

Claude Code con Sonnet 5.6 piensa, y Cohere Transcribe Nano escribe lo que dices, en tu Mac. Solo con Claude tienes todo Dardo. Con otro modelo mantienes una tecla mientras hablas, y una petición larga no sale en una lista en la pantalla.

<details>
<summary>Cómo usar otro modelo</summary>

Crea el archivo `~/.config/dardo/config.toml`:

```toml
provider = "chatgpt:default"
live_provider = "off"
stt = "parakeet:ultra"
```

`provider` piensa. `live_provider` tiene que estar en off con cualquier modelo que no sea Claude. `stt` escribe lo que dices, en 25 idiomas.

| Tienes | `provider` | Hace falta |
|---|---|---|
| Un plan de Claude | `claude-code:claude-sonnet-5-6` | [Claude Code](https://code.claude.com), que la app te consigue |
| Un plan de ChatGPT | `chatgpt:default` | [Codex CLI](https://github.com/openai/codex), con la sesión iniciada |
| Un modelo tuyo | `ollama:`, `lmstudio:`, `vllm:`, `openai-compatible:` | Un modelo que vea imágenes |
| Una clave de API | `openai:`, `anthropic:`, `gemini:`, `openrouter:`, `deepseek:`, `vercel:` | `dardo serve`, el cerebro sin la app. La app no admite claves |

Escuchar todo el rato se llama `live` en ese archivo. Con `off`, pulsa Control dos veces y mantenla pulsada mientras hablas.

Con un plan, Dardo arranca `claude` o `codex` como lo harías tú, y nunca lee cómo has iniciado sesión. Comprueba que las condiciones de tu plan lo permiten.

De los modelos abiertos de Ollama, Dardo prefiere `qwen3-vl:4b-instruct`. Nadie ha medido ninguno todavía, así que no hay ninguno que recomendar.

</details>

<a id="questions"></a>

## Preguntas

**¿Es una copia de Skydive o de Freefall?** De Skydive no: es [una alternativa](#compare). De Freefall tiene lo que hace, cómo dibuja y la mayoría de sus reglas de seguridad. El programa está escrito de nuevo, en Rust. [DIFFERENCES.md](../../DIFFERENCES.md) (en inglés) cuenta qué hay de nuevo.

**¿Me cuesta algo aparte de mi plan de Claude?** No. Tampoco hay que crear ninguna cuenta.

**¿Puedo usar mi plan de Claude así?** Dardo arranca en tu Mac el programa `claude`, tal como lo hizo Anthropic, y nunca ve tu sesión. Dónde se puede usar un plan lo dice Anthropic, y [esta es su página](https://code.claude.com/docs/en/legal-and-compliance#authentication-and-credential-use).

**¿Es mejor que el control del ordenador de Claude Code?** Está hecho para hablarle, y hace clic y escribe también en navegadores y terminales. Para archivos y código, Claude Code es mejor. Nadie ha cronometrado el uno contra el otro.

**¿Puedo escribirle?** En la app no. Desde Claude Code sí: activa **Dejar que otros programas usen Dardo** en los ajustes y escribe «pídele a Dardo que abra el presupuesto y me diga el total».

**¿Tengo que mantener una tecla mientras hablo?** Con Claude no: escucha hasta que lo silencias.

**¿Escucha a todos los que están en la habitación?** Sí. No distingue tu voz de otra. Siléncialo cuando hablen otros: pulsa Control dos veces. Acaba lo que está haciendo, y si vuelves antes de media hora todavía sabe de qué hablabais.

**¿Qué idiomas entiende?** Catorce: español, inglés, francés, alemán, italiano, portugués, neerlandés, polaco, griego, árabe, vietnamita, chino, japonés y coreano. Las órdenes cortas, «sí», «no» y «para» no necesitan a Claude en ninguno de ellos. Yo le hablo en español y en inglés todo el día. Los otros doce solo han oído [las voces de un ordenador](../../BENCHMARKS.md#short-orders-in-other-languages) (la página está en inglés), así que cuéntame qué tal va con la tuya. Sus ventanas están en 50 idiomas: como tu Mac, o como elijas en los ajustes.

**¿Se acuerda de mí?** De lo que le pidas: «recuerda que mi terminal es Ghostty». «¿Qué recuerdas de mí?» te lo dice todo, y «olvídalo todo» lo borra. Está en un archivo de tu Mac, y Claude lo lee junto con lo que dices. No da permiso para nada: para pagar te sigue esperando.

**¿Por qué me sigue una segunda flecha junto al puntero?** Es Dardo. Su luz dice si te está oyendo. Para esconderla hasta que tenga algo que decir, desactiva **Mostrar la flecha junto al ratón** en los ajustes.

**¿Hay uno para Windows o Linux?** Hay una primera versión de prueba para los dos, en un terminal: le escribes, y todavía no tiene voz. Nadie nos ha contado todavía qué tal va en su propio ordenador. [Puedes estrenarla tú](../../docs/preview.md) (en inglés).

<a id="privacy"></a>

## Privacidad

Dardo habla con estos, y con nadie más:

- **Claude**, a través de tu propio Claude Code: tus palabras, cuando ya son texto, e imágenes de tu pantalla. Te pregunta antes de que salga la primera imagen.
- **GitHub**, una vez por hora y cuando abres su panel: si hay una versión nueva.
- **Hugging Face**, una vez: para el modelo de voz.

Tu voz se queda en tu Mac. No hay estadísticas. En la app que tienes delante, los campos de contraseñas, tarjetas y códigos van en negro en las imágenes y no se leen nunca. [La referencia](../../docs/REFERENCE.md#privacy-in-detail) (en inglés) lo cuenta todo.

<a id="safety"></a>

## Seguridad

Un texto en la pantalla puede engañar al agente que lo lee. No dejes a Dardo solo con algo que no querrías que se hiciera.

- Hace lo que le pides sin volver a preguntar.
- Lo que no has mencionado lo anuncia, y espera tres segundos. Di «cancela», haz clic en esa palabra o pulsa Esc.
- **El dinero** espera a tu «sí, paga», todo lo que tardes en encontrar la tarjeta.
- **Los mensajes a tres personas o más** esperan un solo sí para todos, salvo que las hayas nombrado tú a todas. «A Teo no» cuenta en cualquier momento.
- **«No soy un robot»** lo marcas tú. Dardo te enseña la casilla, te espera y sigue.
- Tres interruptores dicen qué puede hacer sin preguntarte: **Enviar mensajes** está activado, y **Pagar** y **Escribir contraseñas**, no.
- Se para si tocas el ratón o el teclado, salvo que trabaje detrás de tus ventanas.
- Al final vuelve a mirar la pantalla. Si no ve que haya funcionado, lo dice.
- Nunca bloquea el Mac, ni cierra tu sesión, ni fuerza a una app a cerrarse.

[Qué espera a que digas que sí](../../docs/REFERENCE.md#what-waits-for-your-yes) está en la referencia, y [SECURITY.md](../../SECURITY.md) dice cómo avisar si encuentras la forma de saltarse estas comprobaciones (los dos en inglés).

<a id="write-to-me"></a>

## Escríbeme

¿Te ha hecho algo bueno, o alguna tontería? Quiero saber las dos cosas: **jm.glezderueda at gmail.com**

Si algo no funciona, mejor una [incidencia](https://github.com/manurueda/dardo/issues). El siguiente al que le pase encuentra ahí la respuesta.

<a id="credits"></a>

## Créditos

- [Walid Boulanouar](https://github.com/walidboulanouar/freefall) y todos los que mandaron cambios a Freefall. Lo que hace, cómo dibuja, su protocolo y la mayoría de sus reglas de seguridad vienen de ahí.
- [gjordj](https://github.com/gjordj) y [cristyansv](https://github.com/cristyansv), que probaron Dardo en Mac que yo no tengo, encontraron lo que fallaba ahí y lo arreglaron.
- [Voice-control-agent](https://github.com/aievolutionpl/Voice-control-agent), de aievolutionpl (MIT), por las teclas de Windows.
- Cohere (Apache 2.0), NVIDIA y Moondream (CC BY 4.0) por los modelos de voz, y melser, istupakov y Olicorne por convertirlos en archivos ONNX.
- [Geist](https://github.com/vercel/geist-font), de Vercel y basement.studio (SIL Open Font License 1.1), por las letras.

[MIT](../../LICENSE), como el original.

## Para quien lee hasta el final

El 22 de diciembre nadie conocía Dardo. Esta línea es lo que vino después. El escalón grande es el día en Hacker News.

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="../../assets/stars-dark.png">
    <img src="../../assets/stars-light.png" alt="Las estrellas de Dardo en GitHub, hora a hora. La línea está a cero casi todo el 23 de diciembre, después sube deprisa y llega a 165 el 25 de diciembre" width="830">
  </picture>
</p>
