//! The language of a task that they typed, or asked for with the keys held.

use dardo_text::tongue::Tongue;

use super::*;

/// In the settings, while it is at work. They asked for it in English, but before they chose
/// Spanish.
#[tokio::test(flavor = "local", start_paused = true)]
async fn its_next_question_is_in_the_language_that_they_choose_meanwhile() {
    for spoken in [false, true] {
        let config = judged_by_words();
        let app_says = config.tongue.clone();
        let lines = ScriptedModel::new(["press cmd+w\npress cmd+q\ndone \"tidy\"\n"]);
        let world = World::with(json!({"mode": "background"}), lines, config);
        let browser = json!({"held": [], "pointer": {"x": 0, "y": 0}, "frontmost_app": "Safari"});
        world.say("client.state", browser).await;
        world.types("tidy up all of this, please", spoken).await;
        assert_eq!(world.waits(), Some(("Close this tab?".into(), false)), "{spoken}");
        *app_says.lock() = Tongue::reading(Some("es"), &["en-US".into()]);
        world.types("OK", spoken).await;
        assert_eq!(world.waits(), Some(("¿Cierro Safari?".into(), false)), "{spoken}");
        assert_eq!(world.app.values("confirm.request", "language"), ["en", "es"]);
        assert_eq!(world.states(), [ACTIVE], "it is the same task");
    }
}
