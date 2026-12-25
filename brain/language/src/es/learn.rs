use crate::learn::{Group, Texts, always, mutes, needs, pressed, tried};

pub const TEXTS: Texts = Texts {
    try_it: "Probar",
    none: "No hay nada con esas palabras",
    quoted: |words| format!("«{words}»"),
    groups: GROUPS,
};

#[rustfmt::skip] // One thing in each line.
const GROUPS: &[Group] = &[
    Group {
        title: "Habla con Dardo",
        things: &[
            always("Habla sin más: te escucha desde el principio"),
            tried("¿Qué hay en mi pantalla?", "Te lo cuenta en pocas palabras"),
            needs("¿Y mañana?", "Sabe de qué hablabais", "Después de otra pregunta"),
            mutes("Control dos veces", "Apaga su micrófono, o lo enciende"),
            always("Mantén pulsadas las teclas de silencio para decirle una sola cosa"),
            needs("Deja de escuchar", "Lo silencia, y para lo que está haciendo", "Dicho en voz alta"),
            needs("Para", "Lo para todo, igual que Esc dos veces", "Mientras trabaja"),
            always("No oye nada mientras estás en una llamada"),
            always("Entiende 14 idiomas, y contesta en el tuyo"),
        ],
    },
    Group {
        title: "Apps y pestañas",
        things: &[
            tried("Abre Notas", "Si ya está abierta, va a ella"),
            tried("Abre la carpeta de Descargas", "O cualquier otra"),
            tried("Abre wikipedia.org", "En su pestaña, si ya está abierta"),
            needs("Ve a la pestaña de Presupuesto", "Esté en la app que esté", "Si la tienes abierta"),
            needs("Siguiente pestaña", "«Pestaña anterior» vuelve atrás", "En una app con pestañas"),
            needs("Nueva pestaña", "«Cierra esta pestaña» la cierra", "En el navegador o la terminal"),
            needs("Cierra las otras pestañas", "Solo se queda esta", "En el navegador"),
            needs("Mueve esta pestaña al final", "La arrastra, y mira si ha llegado", "En el navegador"),
            needs("Ve a la otra ventana", "De la misma app", "Con dos ventanas de una app"),
        ],
    },
    Group {
        title: "En una página",
        things: &[
            tried("Baja", "«Un poco más», o «sube del todo»"),
            needs("Ve a la parte de precios", "«Siguiente sección» va a la que sigue", "En una página con apartados"),
            needs("Atrás", "«Recarga» vuelve a cargar la página", "En el navegador"),
            needs("Haz clic en el primer enlace", "O en un botón, por su nombre", "Donde haya uno"),
            needs("Otra vez", "Repite lo último: página, volumen o brillo", "Justo después"),
        ],
    },
    Group {
        title: "Mensajes y textos",
        things: &[
            needs("Dile a Ana que llego tarde", "", "Donde tengas un chat con Ana"),
            needs("Escribe llego tarde", "Palabra por palabra, hasta dos minutos", "Donde se pueda escribir"),
            needs("Envíalo", "Envía al momento lo que has dictado", "Después de dictar algo"),
            needs("Añade que te llamaré", "Va detrás de lo que has escrito", "Donde hayas escrito algo"),
            needs("Escribe una lista de la compra", "Escribe el texto por ti", "Donde se pueda escribir"),
            needs("Deshaz", "También «copia esto» y «pega»", "Donde se pueda escribir"),
            needs("Pulsa enter", "O cualquier otra tecla", "Donde se pueda escribir"),
        ],
    },
    Group {
        title: "La terminal y Claude Code",
        things: &[
            needs("Tres", "La tercera pestaña", "Con la terminal abierta"),
            needs("Ve a la última pestaña", "", "En la terminal o el navegador"),
            needs("Dile que sí", "Contesta a su pregunta", "Cuando Claude Code pregunte"),
            needs("Dile que pase las pruebas", "Se lo escribe, y lo envía", "Con Claude Code delante"),
            always("Te avisa cuando Claude Code tiene tu mensaje"),
            always("Claude Code puede pedirle cosas, si lo permites en General"),
        ],
    },
    Group {
        title: "Pantalla y sonido",
        things: &[
            tried("Enséñame dónde está el reloj", "Lo señala, sin hacer clic"),
            tried("Haz una captura", "Guarda una imagen de la pantalla"),
            tried("Copia la pantalla", "Una imagen, lista para pegar"),
            always("Dardo sale en tus capturas, si no lo quitas en General"),
            needs("Pasa por mis pestañas, tres segundos cada una", "", "Con varias"),
            needs("Cierra las tarjetas", "Quita lo que Dardo ha puesto en pantalla", "Cuando haya alguna"),
            always("Apunta a una tarjeta: se queda, y puedes copiarla"),
            tried("Sube el volumen", "«Baja el volumen», o «quita el sonido»"),
            needs("Pausa la música", "«Siguiente canción», o «canción anterior»", "Mientras suena"),
            needs("Más brillo", "«Menos brillo» la oscurece", "En la pantalla del propio Mac"),
            tried("Activa Night Shift", "O cualquier otro ajuste de tu Mac"),
        ],
    },
    Group {
        title: "Tu lista y tus palabras",
        things: &[
            tried("Apunta comprar leche", "En tu lista de pendientes"),
            tried("¿Qué tengo en mi lista?", ""),
            needs("Ya tengo la leche", "La quita de tu lista", "Con la leche en tu lista"),
            needs("Recuerda que uso Safari", "Y lo tendrá en cuenta", "Con lo que deba saber"),
            tried("¿Qué recuerdas de mí?", "También puede olvidarlo"),
            needs("Cuando diga correo, abre Gmail", "Después, di solo correo", "Con tus palabras"),
            needs("Apréndete Siobhan", "Oye ese nombre, y lo escribe bien", "Con un nombre que uses"),
            needs("Quiero silenciarte con Opción y Espacio", "Cambia las teclas", "Con las que quieras"),
        ],
    },
    Group {
        title: "Encargos largos",
        things: &[
            always("Pídele tres cosas o más, y una lista dice por dónde va"),
            always("Lo que pidas mientras tanto espera su turno"),
            needs("Haz lo que pone esta nota", "Paso a paso y hasta el final", "Con una nota de pasos delante"),
            needs("Escribe a cada uno lo suyo", "Un solo sí para todos", "Con tres personas o más"),
            needs("Sigue", "Retoma su lista donde iba", "Después de pararlo"),
            needs("Ordena Descargas en segundo plano", "Te deja el ratón", "Con lo que pidas"),
            needs("Trabaja detrás de mis ventanas", "Desde ahora, el ratón es tuyo", "Cuando necesites el ratón"),
            always("Cierra las páginas que ha abierto para buscar algo"),
            always("Sin internet espera, y sigue cuando vuelve"),
            needs("Reporta esto", "Escribe un informe, y lo envías tú", "Después de que algo falle"),
        ],
    },
    Group {
        title: "Tú decides",
        things: &[
            always("Antes de hacer lo que no has pedido, espera"),
            needs("Cancela", "Lo para, y dice que no a las preguntas", "Mientras trabaja o pregunta"),
            needs("Sí", "«Adelante» también vale", "Cuando te pregunte"),
            needs("Sí a todo", "No pregunta más en ese encargo", "Cuando pregunte demasiado"),
            needs("Sí, paga", "Para pagar, un sí a secas no basta", "Cuando pregunte si paga"),
            needs("Escribe a Ana, pero pregúntame antes", "Espera tu sí", "Con lo que pidas"),
            always("Toca el ratón o el teclado, y para"),
        ],
    },
    Group {
        title: "El propio Dardo",
        things: &[
            tried("Abre los ajustes de Dardo", ""),
            tried("Abre el historial de Dardo", "Tus últimas 200 peticiones"),
            tried("¿Qué hay de nuevo?", "Lo último que puedes probar"),
            tried("¿Cuánto has gastado hoy?", "Los tokens, y lo que cuestan"),
            needs("Esconde la flecha del ratón", "O cambia cualquier otro ajuste", "Cuando te estorbe"),
            pressed("Mayúsculas, Comando y Espacio", "Abre su menú donde estés"),
            always("Se pone al día solo, cuando no lo usas"),
            always("Puede guardar tus peticiones 14 días, en tu Mac"),
            always("Puede grabar tu voz, para saber qué oyó mal"),
            always("VoiceOver lee sus respuestas y sus botones"),
        ],
    },
];
