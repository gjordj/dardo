//! Buttons whose names say what they do and nothing more, and what the user is told of them.

use dardo_language::asks::Texts;

use crate::effect::Effect;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Kind {
    Send,
    SendMessage,
    SendMail,
    Publish,
    Pay,
    Buy,
    Order,
    SendMoney,
    Delete,
    Remove,
    EmptyTrash,
    Leave,
    SignIn,
}

impl Kind {
    /// `about`: the amount, or what a dialog asks to delete, in its quotes.
    pub fn told(self, about: Option<&str>, asks: &Texts) -> String {
        match (self, about) {
            (Kind::Send | Kind::SendMessage | Kind::SendMail | Kind::SendMoney, Some(amount)) => asks.send(amount),
            (Kind::Send, None) => asks.send_it.into(),
            (Kind::SendMessage, None) => asks.send_message.into(),
            (Kind::SendMail, None) => asks.send_mail.into(),
            (Kind::SendMoney, None) => asks.send_money.into(),
            (Kind::Publish, _) => asks.publish.into(),
            (Kind::Pay | Kind::Buy | Kind::Order, Some(amount)) => asks.pay(amount),
            (Kind::Pay, None) => asks.pay_it.into(),
            (Kind::Buy, None) => asks.buy_it.into(),
            (Kind::Order, None) => asks.order_it.into(),
            (Kind::Delete, Some(it)) => asks.delete(it),
            (Kind::Delete, None) => asks.delete_it.into(),
            (Kind::Remove, Some(it)) => asks.remove(it),
            (Kind::Remove, None) => asks.remove_it.into(),
            (Kind::EmptyTrash, _) => asks.empty_trash.into(),
            (Kind::Leave, _) => asks.leave.into(),
            (Kind::SignIn, _) => asks.sign_in.into(),
        }
    }
}

/// A button whose name says what it does and nothing more.
pub(crate) struct Named {
    pub does: Effect,
    /// The whole name, in small letters without accents, signs and amounts.
    pub names: &'static str,
    pub is: Kind,
}

/// Of each effect the first also says what an "OK" in a dialog does.
pub(crate) const BUTTONS: &[Named] = &[
    Named {
        does: Effect::Sends,
        names: "send|submit|enviar|mandar",
        is: Kind::Send,
    },
    Named {
        does: Effect::Sends,
        names: "send (?:a |the )?message|enviar (?:el |un )?mensaje",
        is: Kind::SendMessage,
    },
    Named {
        does: Effect::Sends,
        names: "send (?:an? |the )?(?:e ?)?mail|enviar (?:el |un )?(?:correo|e ?mail)",
        is: Kind::SendMail,
    },
    Named {
        does: Effect::Sends,
        names: "publish|post|tweet|publicar",
        is: Kind::Publish,
    },
    Named {
        does: Effect::Pays,
        names: "pay|make (?:the |a )?payment|pagar|(?:hacer|realizar) (?:el |un )?pago|(?:confirm|confirmar) (?:the |el )?(?:payment|pago)",
        is: Kind::Pay,
    },
    Named {
        does: Effect::Pays,
        names: "buy|purchase|comprar",
        is: Kind::Buy,
    },
    Named {
        does: Effect::Pays,
        names: "(?:place|submit|confirm|complete) (?:an |the |my |your )?order|order(?: now)?|\
                (?:hacer|realizar|tramitar|confirmar|finalizar|completar) (?:el |un |mi |tu )?pedido|pedir(?: ahora)?",
        is: Kind::Order,
    },
    Named {
        does: Effect::Pays,
        names: "send (?:the )?money|transfer(?: (?:the )?(?:money|funds))?|enviar (?:el )?dinero|transferir(?: (?:el )?dinero)?",
        is: Kind::SendMoney,
    },
    Named {
        does: Effect::Deletes,
        names: "delete|erase|move to (?:the )?(?:trash|bin)|borrar|eliminar|suprimir|(?:enviar|mover|trasladar) a la papelera",
        is: Kind::Delete,
    },
    Named {
        does: Effect::Deletes,
        names: "remove",
        is: Kind::Remove,
    },
    Named {
        does: Effect::Deletes,
        names: "empty (?:the )?(?:trash|bin)|vaciar (?:la )?papelera",
        is: Kind::EmptyTrash,
    },
    Named {
        does: Effect::Leaves,
        names: "unsubscribe|cancel (?:my |the |your )?subscription|dar(?:me|se) de baja|cancelar (?:la |mi |tu )?suscripcion",
        is: Kind::Leave,
    },
    Named {
        does: Effect::SignsIn,
        names: "sign in|log ?in|iniciar sesion",
        is: Kind::SignIn,
    },
];

/// They agree to what stands beside them. The whole name.
pub(crate) const AGREES: &str = "ok|okay|yes|confirm|continue|accept|agree|done|si|confirmar|continuar|aceptar|hecho";
/// "Yes, delete" and "Delete now" say no more than "Delete".
pub(crate) const BEFORE_IT: &str = "(?:yes|ok|confirm|si|confirmar|aceptar)(?: (?:and|y))?";
pub(crate) const AFTER_IT: &str =
    "it|now|anyway|forever|permanently|ahora|ya|de todos modos|definitivamente|para siempre";
