use crate::limits::Texts;

pub const TEXTS: Texts = Texts {
    percent: |percent| format!("{percent} %"),
    of_the_week: |percent, until| format!("{percent} % de esta semana, {until}"),
    of_hours: |percent, hours, until| format!("{percent} % de estas {hours} horas, {until}"),

    shows: "Mostrar mi uso de Claude en la barra de menús",
    no_plan: "Solo con un plan de Claude",
};
