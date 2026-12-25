use crate::limits::Texts;

pub const TEXTS: Texts = Texts {
    percent: |percent| format!("{percent} %"),
    used: |percent, until| format!("{percent} % usado, {until}"),
    of_the_week: |percent, until| format!("Uso de Claude: {percent} % de esta semana, {until}"),
    of_hours: |percent, hours, until| format!("Uso de Claude: {percent} % de estas {hours} horas, {until}"),

    shows: "Mostrar mi uso de Claude en la barra de menús",
    no_plan: "Solo con un plan de Claude",
};
