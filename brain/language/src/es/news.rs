use crate::learn::{always, needs, tried};
use crate::news::{Date, Texts, Version, When, on};

pub const TEXTS: Texts = Texts {
    head,
    older: "Anteriores",
    is_new: "Nuevo",
    is_better: "Mejor",
    versions: VERSIONS,
};

const MONTHS: [&str; 12] = [
    "enero",
    "febrero",
    "marzo",
    "abril",
    "mayo",
    "junio",
    "julio",
    "agosto",
    "septiembre",
    "octubre",
    "noviembre",
    "diciembre",
];

fn head(number: &str, when: When) -> String {
    let month = |date: Date| MONTHS[usize::from(date.month) - 1];
    match when {
        When::Today => format!("{number}, hoy"),
        When::Yesterday => format!("{number}, ayer"),
        When::ThisYear(date) => format!("{number}, {} de {}", date.day, month(date)),
        When::YearsAgo(date) => format!("{number}, {} de {} de {}", date.day, month(date), date.year),
    }
}

#[rustfmt::skip] // One thing in each line.
const VERSIONS: &[Version] = &[
    Version {
        number: "0.4.88",
        date: on(2026, 12, 25),
        new: &[
            needs("Ya está", "Sigue desde ahí", "Cuando te enseñe algo que solo puedes hacer tú"),
        ],
        better: &[
            "«No soy un robot»: lo marcas tú, y Dardo hace lo demás",
            "Claude ya no ve tus tarjetas, códigos ni apps de contraseñas",
            "Si un pago falla, para reintentar espera a tu «sí, paga»",
            "Y también si el precio cambia una y otra vez",
        ],
    },
    Version {
        number: "0.4.87",
        date: on(2026, 12, 25),
        new: &[
            always("Tu uso de Claude en la barra de menús: actívalo en General"),
        ],
        better: &[
            "La flecha enseña cuándo piensa, también entre dos pasos",
            "En un formulario lee lo que pone cada lista, aunque no se vea",
        ],
    },
    Version {
        number: "0.4.86",
        date: on(2026, 12, 25),
        new: &[
            needs("Cómpralo", "Una tarjeta: cuánto es y en qué tienda", "En el último botón de una tienda"),
        ],
        better: &[
            "Solo «sí, paga» paga: con un «sí» a secas no pasa nada",
            "Si el precio cambia mientras espera, vuelve a preguntar",
            "«Pagado» solo sale cuando la tienda confirma el pedido",
        ],
    },
    Version {
        number: "0.4.85",
        date: on(2026, 12, 25),
        new: &[
            needs("Ve a la tercera", "Esa pestaña: basta con su número", "En la terminal"),
            needs("Ve a la siguiente", "«Vuelve a la anterior» vuelve", "Después de ir a una pestaña"),
        ],
        better: &[
            "Nunca paga una segunda vez por su cuenta: te pregunta",
            "Una pestaña por su número: «pestaña tres», en 14 idiomas",
            "Después de buscar sigue sin esperar",
        ],
    },
    Version {
        number: "0.4.84",
        date: on(2026, 12, 25),
        new: &[],
        better: &[
            "Si hay dos Anas, pregunta a cuál, también en «Al momento»",
        ],
    },
    Version {
        number: "0.4.83",
        date: on(2026, 12, 25),
        new: &[
            needs("Sí a todo", "No pregunta más en ese encargo", "Cuando pregunte demasiado"),
        ],
        better: &[
            "En «Al momento» ya no se para a preguntar a cada paso",
            "«Paga» en lo que le dictas a Claude ya no es un pago",
            "Lo que opinas de algo que hizo Claude le llega sin preguntas",
            "Rellena los campos de números de Figma sin parar en cada uno",
        ],
    },
    Version {
        number: "0.4.82",
        date: on(2026, 12, 25),
        new: &[
            needs("Haz lo que pone esta nota", "Paso a paso y hasta el final", "Con una nota de pasos delante"),
            needs("Escribe a cada uno lo suyo", "Un solo sí para todos", "Con tres personas o más"),
        ],
        better: &[
            "Después de pararlo, «sigue» retoma su lista donde iba",
            "Si algo no sale seis veces seguidas, para y dice en qué",
            "Su lista tiene hasta 40 pasos, y dice cuáles se ha saltado",
        ],
    },
    Version {
        number: "0.4.81",
        date: on(2026, 12, 25),
        new: &[
            always("Las órdenes cortas van al momento en los 14 idiomas"),
        ],
        better: &[
            "«Onglet suivant» y «Nächster Tab» no necesitan a Claude",
            "«Ouvre Notes» abre la app nada más decirlo",
        ],
    },
    Version {
        number: "0.4.80",
        date: on(2026, 12, 25),
        new: &[
            always("Todo Dardo está en una ventana, con una lista"),
            always("Qué le puedes decir y qué hay de nuevo, cada uno en su página"),
            always("Lo que enseña puede estar en español o en inglés"),
            always("Tu lista se queda en pequeño en la esquina"),
            always("«Sí», «no» y «para» valen en 14 idiomas"),
            needs("Recuerda que uso Safari", "Y lo tendrá en cuenta", "Con lo que deba saber"),
            needs("Activa el wifi", "Pulsa el interruptor, si está apagado", "Donde lo haya"),
        ],
        better: &[
            "Antes de pagar pregunta, y solo vale «sí, paga»",
            "Enviar, pagar y escribir contraseñas: un interruptor cada uno",
            "Los menús también van por su nombre: «pulsa Exportar»",
            "Encuentra un botón por la primera línea de lo que dice",
            "«Abre los ajustes de cámara» abre esa página de Privacidad",
            "Espera a una página lenta antes de decir «no se ha enviado»",
        ],
    },
    Version {
        number: "0.4.79",
        date: on(2026, 12, 25),
        new: &[
            needs("Pulsa Guardar", "Un botón por su nombre, al momento", "Donde lo haya"),
            always("Dardo para Windows y Linux: una primera prueba, sin voz"),
        ],
        better: &[
            "Un clic vale también en una ventana de detrás",
            "«Para Dardo», detrás de lo que pides, ya no lo para",
        ],
    },
    Version {
        number: "0.4.78",
        date: on(2026, 12, 24),
        new: &[
            always("Lo que añades durante un trabajo largo va a ese trabajo"),
            always("Un archivo se abre por su ruta, en su app"),
        ],
        better: &[
            "Dice que algo está abierto cuando ya lo está",
            "Sin micrófono, dice qué falta",
        ],
    },
    Version {
        number: "0.4.77",
        date: on(2026, 12, 24),
        new: &[
            always("La flecha que va junto al ratón se puede quitar, en General"),
            always("⌥⇧⌘ solas pueden silenciarlo"),
            always("El historial tiene fotos pequeñas de lo que ha abierto"),
        ],
        better: &[
            "Recuerda lo que le dijiste hace cuarenta peticiones",
            "Silenciarlo no corta nada: sigue hasta el final",
            "Después de un silencio aún sabe de qué hablabais",
            "Cierra las páginas que ha abierto para buscar algo",
            "Su lista se va cuando pasas a otra cosa",
            "Dardo sale en tus capturas y grabaciones",
            "El historial tiene una línea por cada cosa que hizo",
            "El historial dice qué te preguntó",
            "Te avisa cuando Claude Code tiene tu mensaje",
            "«Cuatro» encuentra la cuarta pestaña aunque esté trabajando",
            "«Vete a Dardo» va a tu pestaña sobre Dardo",
            "Sabe ir a la otra ventana de una app",
            "«Para Dardo» también puede ser «para el programa Dardo»",
            "«Sí, porfa» y «eh, sí» son un sí",
            "Lo que dictas no va a un programa sin ventana",
            "«Reporta esto» habla de lo último que ha fallado",
            "La primera vez, dice qué falta y qué hacer",
        ],
    },
    Version {
        number: "0.4.76",
        date: on(2026, 12, 24),
        new: &[],
        better: &[
            "«Dile que sí» contesta a la pregunta de Claude Code",
            "«Uno» encuentra su pestaña aunque salga un letrero",
            "Contesta en tu idioma",
            "Pasa por páginas que se mueven",
            "Busca versión nueva una vez por hora",
            "Borrar las grabaciones no borra nada más",
        ],
    },
    Version {
        number: "0.4.75",
        date: on(2026, 12, 24),
        new: &[],
        better: &[
            "Funciona en los MacBook Pro 14 y 16 y en el Air 15",
            "Lo encontró y lo arregló cristyansv",
        ],
    },
    Version {
        number: "0.4.74",
        date: on(2026, 12, 24),
        new: &[],
        better: &[
            "Un encargo ya no se queda a medias sin avisarte",
            "Gasta menos de tu plan de Claude",
            "Claude Code te dice qué paso espera tu sí",
        ],
    },
    Version {
        number: "0.4.73",
        date: on(2026, 12, 24),
        new: &[
            tried("Apunta comprar leche", "Una lista tuya"),
        ],
        better: &[
            "Lo que quieres apuntar en Claude Code va allí",
            "Menos ruidos se confunden con un atajo tuyo",
        ],
    },
    Version {
        number: "0.4.72",
        date: on(2026, 12, 24),
        new: &[],
        better: &[
            "Entiende tus propios atajos muchas más veces",
        ],
    },
    Version {
        number: "0.4.71",
        date: on(2026, 12, 24),
        new: &[],
        better: &[
            "Cambiar un ajuste ya no corta lo que está haciendo",
            "Si lo mandas detrás de tus ventanas, sigue en su app",
        ],
    },
    Version {
        number: "0.4.70",
        date: on(2026, 12, 24),
        new: &[],
        better: &[
            "Te avisa cuando Claude no da respuesta",
            "«En segundo plano» empieza enseguida, sin preguntar",
        ],
    },
    Version {
        number: "0.4.69",
        date: on(2026, 12, 24),
        new: &[],
        better: &[
            "Al elegir las teclas de silencio, te dice qué falta",
            "Cambiarlas de viva voz te pregunta una sola vez",
        ],
    },
    Version {
        number: "0.4.68",
        date: on(2026, 12, 24),
        new: &[],
        better: &[
            "También abre y guarda archivos detrás de tus ventanas",
        ],
    },
    Version {
        number: "0.4.67",
        date: on(2026, 12, 24),
        new: &[
            always("Claude Code puede pedirle cosas a Dardo, y tú decides"),
        ],
        better: &[
            "Nada más abrirse, lo que dictas va a tu campo",
            "Ya no se le escapa lo que pregunta una app lenta",
        ],
    },
    Version {
        number: "0.4.66",
        date: on(2026, 12, 24),
        new: &[],
        better: &[
            "Lo que dices antes de silenciarlo se hace igual",
            "Ve lo que una app pregunta en el último momento",
            "Un «sí» solo cuenta cuando ha preguntado algo",
            "En silencio, la cuenta atrás te enseña la tecla Esc",
        ],
    },
    Version {
        number: "0.4.65",
        date: on(2026, 12, 24),
        new: &[],
        better: &[
            "Entiende mucho mejor «vete a» una app o pestaña",
            "También entiende las órdenes después de «vale»",
            "Entiende mejor los números del uno al nueve",
            "Si una versión nueva falla al abrirse, vuelve la anterior",
        ],
    },
    Version {
        number: "0.4.64",
        date: on(2026, 12, 24),
        new: &[
            needs("Trabaja detrás de mis ventanas", "Ahora se puede decir", "Si quieres el ratón"),
        ],
        better: &[
            "Lo que no ha funcionado te lo dice en tu idioma",
            "El historial dice qué buscaba cada clic",
        ],
    },
    Version {
        number: "0.4.63",
        date: on(2026, 12, 24),
        new: &[
            tried("Copia la pantalla", "Y ves la imagen"),
        ],
        better: &[
            "«Añade que llego tarde» va detrás de lo que escribiste",
        ],
    },
    Version {
        number: "0.4.62",
        date: on(2026, 12, 24),
        new: &[
            needs("Cuando diga correo, abre Gmail", "Atajos tuyos", "Con tus palabras"),
            tried("¿Qué hay de nuevo?", "Enseña lo que ha cambiado"),
            always("Al empezar, tienes cuatro cosas para probar"),
        ],
        better: &[],
    },
    Version {
        number: "0.4.61",
        date: on(2026, 12, 24),
        new: &[
            always("Un panel nuevo bajo el icono, con tus últimas cinco peticiones"),
        ],
        better: &[
            "Lo que ya está abierto no se abre otra vez",
            "Dice qué falta, con un botón para arreglarlo",
        ],
    },
    Version {
        number: "0.4.60",
        date: on(2026, 12, 24),
        new: &[
            needs("Reporta esto", "Escribe un informe, y lo envías tú", "Después de que algo falle"),
        ],
        better: &[
            "Pide sus ventanas con tus propias palabras",
        ],
    },
    Version {
        number: "0.4.59",
        date: on(2026, 12, 24),
        new: &[
            tried("Abre los ajustes de Dardo", "Y sus otras ventanas"),
            always("Nómbrale uno de sus ajustes, y lo cambia"),
        ],
        better: &[
            "Solo tú puedes cambiar cómo funciona Dardo",
        ],
    },
    Version {
        number: "0.4.58",
        date: on(2026, 12, 24),
        new: &[
            always("«Cancela» también es un botón, con el tiempo que queda"),
            always("Su luz te explica una vez qué significa"),
        ],
        better: &[
            "Entiende un «sí» corto",
        ],
    },
    Version {
        number: "0.4.57",
        date: on(2026, 12, 23),
        new: &[
            always("Ves lo que espera mientras está ocupado"),
        ],
        better: &[
            "Ya no se queda colgado si guardas los auriculares",
            "Los textos largos llegan enteros a iTerm2, por gjordj",
            "Te dice cuándo una app se queda detrás, por gjordj",
        ],
    },
    Version {
        number: "0.4.56",
        date: on(2026, 12, 23),
        new: &[],
        better: &[
            "Los mensajes ya no acaban en el chat equivocado",
        ],
    },
    Version {
        number: "0.4.55",
        date: on(2026, 12, 23),
        new: &[],
        better: &[
            "Tu texto llega de verdad a los terminales ocupados",
            "Los chats y correos web reciben su texto",
            "En segundo plano, el texto no va a otra ventana",
            "Ya no se cierra si le pides que se abra",
            "Todo esto es obra de gjordj",
        ],
    },
    Version {
        number: "0.4.54",
        date: on(2026, 12, 23),
        new: &[],
        better: &[
            "El aviso de silencio te enseña qué tecla pulsar",
            "Descansa mientras no pasa nada",
        ],
    },
    Version {
        number: "0.4.53",
        date: on(2026, 12, 23),
        new: &[
            always("Los encargos con varias partes siempre llevan lista"),
        ],
        better: &[
            "La parte que necesita tu palabra te espera",
            "«Cancela» no toca el correo que estás escribiendo",
        ],
    },
    Version {
        number: "0.4.52",
        date: on(2026, 12, 23),
        new: &[
            always("Te avisa cuando Claude está tardando"),
        ],
        better: &[
            "Un «sí» mal oído ya no cierra la pregunta",
        ],
    },
    Version {
        number: "0.4.51",
        date: on(2026, 12, 23),
        new: &[
            needs("Cancela", "También dice que no a lo que pregunta una app", "Cuando una app pregunte"),
        ],
        better: &[],
    },
    Version {
        number: "0.4.50",
        date: on(2026, 12, 23),
        new: &[],
        better: &[
            "Si Claude no contesta, vuelve a preguntarle",
        ],
    },
    Version {
        number: "0.4.49",
        date: on(2026, 12, 23),
        new: &[
            always("No oye nada mientras estás en una llamada"),
        ],
        better: &[],
    },
    Version {
        number: "0.4.48",
        date: on(2026, 12, 23),
        new: &[],
        better: &[
            "Una pausa ya no parte en dos lo que pides",
        ],
    },
    Version {
        number: "0.4.47",
        date: on(2026, 12, 23),
        new: &[
            always("El historial tiene cada petición, paso a paso"),
        ],
        better: &[],
    },
    Version {
        number: "0.4.46",
        date: on(2026, 12, 23),
        new: &[],
        better: &[
            "Comprueba que tu texto está puesto antes de enviarlo",
        ],
    },
    Version {
        number: "0.4.45",
        date: on(2026, 12, 23),
        new: &[],
        better: &[
            "Al día con los servicios para los que tienes una clave",
        ],
    },
    Version {
        number: "0.4.44",
        date: on(2026, 12, 23),
        new: &[],
        better: &[
            "«Vete a» una pestaña o una app, al momento",
            "En el terminal, bajar y cerrar pestañas es inmediato",
        ],
    },
    Version {
        number: "0.4.43",
        date: on(2026, 12, 23),
        new: &[
            always("Elige de uno a diez segundos para cancelar, o ninguno"),
        ],
        better: &[],
    },
    Version {
        number: "0.4.42",
        date: on(2026, 12, 23),
        new: &[
            always("Sin internet su flecha es roja, y tu petición espera"),
        ],
        better: &[
            "Dos pestañas cerradas seguidas son dos de verdad",
            "Comprueba que la pestaña que arrastra se ha movido",
        ],
    },
    Version {
        number: "0.4.41",
        date: on(2026, 12, 23),
        new: &[
            needs("Dos", "Va a esa pestaña de tu terminal", "Con la terminal abierta"),
            always("Tras actualizarse, una lista te cuenta las novedades"),
        ],
        better: &[],
    },
    Version {
        number: "0.4.40",
        date: on(2026, 12, 23),
        new: &[],
        better: &[
            "Las respuestas enseñan sus botones solo si apuntas a ellas",
        ],
    },
    Version {
        number: "0.4.39",
        date: on(2026, 12, 23),
        new: &[],
        better: &[
            "«Mueve esta pestaña al final» mueve la correcta",
            "Lo que dices va a tu app, aunque sus ajustes estén abiertos",
        ],
    },
    Version {
        number: "0.4.38",
        date: on(2026, 12, 23),
        new: &[
            always("El menú dice lo que cuestan los tokens de hoy, más o menos"),
        ],
        better: &[],
    },
    Version {
        number: "0.4.37",
        date: on(2026, 12, 23),
        new: &[],
        better: &[
            "Una ventana de AirDrop abierta ya no lo para",
            "Entiende mejor «pon» y «haz»",
        ],
    },
    Version {
        number: "0.4.36",
        date: on(2026, 12, 23),
        new: &[],
        better: &[
            "Entiende los nombres largos de las apps",
        ],
    },
    Version {
        number: "0.4.35",
        date: on(2026, 12, 23),
        new: &[],
        better: &[
            "Una palabra parecida ya no abre una app",
        ],
    },
    Version {
        number: "0.4.34",
        date: on(2026, 12, 23),
        new: &[],
        better: &[
            "Basta una parte del nombre para abrir una app",
            "Entiende mucho mejor los nombres de tus apps",
        ],
    },
    Version {
        number: "0.4.33",
        date: on(2026, 12, 23),
        new: &[],
        better: &[
            "Conoce los nombres de las apps que tienes",
        ],
    },
    Version {
        number: "0.4.32",
        date: on(2026, 12, 23),
        new: &[],
        better: &[
            "Ve las páginas nada más abrir Chrome",
        ],
    },
    Version {
        number: "0.4.31",
        date: on(2026, 12, 23),
        new: &[],
        better: &[
            "Entiende órdenes en español con nombres de apps en inglés",
            "Un clic en un botón desactivado ya no cuenta como hecho",
        ],
    },
    Version {
        number: "0.4.30",
        date: on(2026, 12, 23),
        new: &[
            always("Puede guardar 14 días de lo que pides"),
            always("Puede grabar tu voz siete días, en tu Mac"),
        ],
        better: &[
            "Un clic que no cambia nada ya no cuenta como hecho",
            "Dice que escucha solo cuando ya te oye",
        ],
    },
    Version {
        number: "0.4.29",
        date: on(2026, 12, 23),
        new: &[
            needs("Ve a la pestaña de Presupuesto", "Por su nombre", "Si la tienes abierta"),
            always("Los encargos largos enseñan una lista que se va tachando"),
            always("Si algo falla, una tarjeta dice qué ha intentado"),
        ],
        better: &[],
    },
    Version {
        number: "0.4.28",
        date: on(2026, 12, 23),
        new: &[],
        better: &[
            "Oye tu primera palabra desde el principio",
            "La app se abre mientras Claude aún piensa",
            "Mira la pantalla en la que estás",
        ],
    },
    Version {
        number: "0.4.27",
        date: on(2026, 12, 23),
        new: &[
            always("Dice si tu mensaje se ha enviado o está en cola"),
        ],
        better: &[
            "«Envíalo» lo envía al momento",
        ],
    },
    Version {
        number: "0.4.26",
        date: on(2026, 12, 23),
        new: &[
            always("«Ultra fast» lo hace todo sin cuenta atrás"),
        ],
        better: &[
            "Vuelve a encontrar tus auriculares al quitar el silencio",
        ],
    },
    Version {
        number: "0.4.25",
        date: on(2026, 12, 22),
        new: &[
            always("El menú enseña los tokens de hoy"),
        ],
        better: &[
            "Arrastrar funciona también en apps ocupadas",
        ],
    },
    Version {
        number: "0.4.24",
        date: on(2026, 12, 22),
        new: &[],
        better: &[
            "Los encargos largos no tienen límite de pasos ni tiempo",
        ],
    },
    Version {
        number: "0.4.23",
        date: on(2026, 12, 22),
        new: &[],
        better: &[
            "Nota antes que has terminado de hablar",
            "Ya no dice «enviado» cuando no lo está",
            "Con la pantalla bloqueada, nada se hace solo",
        ],
    },
    Version {
        number: "0.4.22",
        date: on(2026, 12, 22),
        new: &[],
        better: &[
            "Los mensajes a un terminal ocupado se envían de verdad",
        ],
    },
    Version {
        number: "0.4.21",
        date: on(2026, 12, 22),
        new: &[],
        better: &[
            "Tus AirPods siguen conectados",
            "Lo que pides ahora va antes que un encargo largo",
            "Lo dictado se queda ahí hasta que dices «envíalo»",
        ],
    },
    Version {
        number: "0.4.19",
        date: on(2026, 12, 22),
        new: &[
            always("Te avisa cuando no puede oírte"),
        ],
        better: &[],
    },
    Version {
        number: "0.4.18",
        date: on(2026, 12, 22),
        new: &[],
        better: &[
            "«Sigue» es un sí, y «gracias» no lo detiene",
        ],
    },
    Version {
        number: "0.4.17",
        date: on(2026, 12, 22),
        new: &[
            always("Un diario privado en tu Mac de lo que falla"),
        ],
        better: &[],
    },
    Version {
        number: "0.4.16",
        date: on(2026, 12, 22),
        new: &[],
        better: &[
            "Un «no» en el último momento también cuenta",
        ],
    },
    Version {
        number: "0.4.15",
        date: on(2026, 12, 22),
        new: &[],
        better: &[
            "Puedes pararte a pensar a mitad de una frase",
            "La cuenta atrás se para digas lo que digas, salvo «sí»",
        ],
    },
    Version {
        number: "0.4.14",
        date: on(2026, 12, 22),
        new: &[],
        better: &[
            "Dicta hasta dos minutos seguidos",
            "Entiende tus propias palabras muchas más veces",
            "VoiceOver lee las respuestas de las tarjetas",
        ],
    },
    Version {
        number: "0.4.13",
        date: on(2026, 12, 22),
        new: &[
            always("Control dos veces lo silencia, y otras dos lo despiertan"),
            always("Sin soltar Control, le dices una cosa aunque esté en silencio"),
        ],
        better: &[
            "Las actualizaciones llegan antes, cuando no le hablas",
            "Las órdenes sencillas tardan casi la mitad",
        ],
    },
    Version {
        number: "0.4.12",
        date: on(2026, 12, 22),
        new: &[
            needs("Apréndete Siobhan", "Tus propias palabras, como nombres", "Con un nombre que uses"),
        ],
        better: &[
            "Lo que dictas nunca se pierde",
            "VoiceOver lee la respuesta que sale junto al puntero",
        ],
    },
    Version {
        number: "0.4.11",
        date: on(2026, 12, 22),
        new: &[],
        better: &[
            "Se abre sin avisos de macOS",
            "Dice con palabras claras lo que va a hacer",
        ],
    },
    Version {
        number: "0.4.10",
        date: on(2026, 12, 22),
        new: &[
            always("Pasa por tus pestañas, unos segundos cada una"),
            needs("Ve a la parte de precios", "Cualquier parte, por su nombre", "En una página con apartados"),
        ],
        better: &[
            "Entiende todos los idiomas de tu Mac",
        ],
    },
    Version {
        number: "0.4.9",
        date: on(2026, 12, 22),
        new: &[
            always("Letra más grande para sus respuestas, si quieres"),
        ],
        better: &[
            "Si preguntas algo antes de un pago, contesta y espera",
        ],
    },
    Version {
        number: "0.4.8",
        date: on(2026, 12, 22),
        new: &[],
        better: &[
            "Te escucha nada más actualizarse",
        ],
    },
    Version {
        number: "0.4.7",
        date: on(2026, 12, 22),
        new: &[],
        better: &[
            "«Todavía no» también frena un pago",
            "Lo importante de cada respuesta va en negrita",
        ],
    },
    Version {
        number: "0.4.6",
        date: on(2026, 12, 22),
        new: &[
            always("Cuenta atrás antes de hacer lo que no has pedido"),
            needs("Pregúntame antes", "Cuando quieras decidir tú", "Con lo que pidas"),
        ],
        better: &[
            "«Pulsa enter» funciona al momento",
        ],
    },
    Version {
        number: "0.4.5",
        date: on(2026, 12, 22),
        new: &[
            always("Te instala Claude Code"),
        ],
        better: &[
            "Una descarga cortada sigue donde se quedó",
        ],
    },
    Version {
        number: "0.4.4",
        date: on(2026, 12, 22),
        new: &[
            always("Te oye sin que tengas que elegir nada"),
            always("El historial se puede borrar"),
        ],
        better: &[],
    },
    Version {
        number: "0.4.3",
        date: on(2026, 12, 22),
        new: &[
            always("Un menú y unas ventanas nuevas"),
        ],
        better: &[
            "«Abre Música» abre la app, no la carpeta",
        ],
    },
    Version {
        number: "0.4.2",
        date: on(2026, 12, 22),
        new: &[
            always("Se mantiene al día él solo"),
            needs("Deja de escuchar", "Apaga su micrófono", "Dicho en voz alta"),
            always("El primer arranque es una página con un botón"),
        ],
        better: &[],
    },
    Version {
        number: "0.4.1",
        date: on(2026, 12, 22),
        new: &[
            always("Siléncialo con un toque"),
            needs("Ve a la siguiente parte", "Avanza por la página", "En una página con apartados"),
        ],
        better: &[
            "Nunca bloquea tu Mac ni fuerza el cierre de una app",
        ],
    },
    Version {
        number: "0.4.0",
        date: on(2026, 12, 22),
        new: &[
            always("Te escucha desde el principio"),
            always("Hace lo que pides sin preguntar"),
            always("Contesta a sus preguntas en voz alta"),
            tried("Baja", "Al momento, igual que «haz una captura»"),
        ],
        better: &[
            "Un aspecto nuevo",
        ],
    },
];
