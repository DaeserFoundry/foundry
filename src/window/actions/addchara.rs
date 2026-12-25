use gtk::glib::{Variant, object::ObjectExt};
use tracing::{error, info};

use crate::{dialogs::choice::EntryChoice, utils::FoundryAction, window::FoundryWindow};

pub const ADDCHARA_ACTION: &'static str = "win.addcharacter";
pub struct AddCharaAction;

impl FoundryAction<FoundryWindow> for AddCharaAction {
    fn name(&self) -> &'static str {
        ADDCHARA_ACTION
    }

    fn handle(&self, caller: &FoundryWindow, _: &str, _: Option<&Variant>) {
        match caller
            .project()
            .campaign()
            .add_chara(format!("unnamed-{}", caller.project().get_ct()))
        {
            Err(why) => error!("Couldn't create character: {:?}", why),
            Ok(chara) => {
                info!("Created character {}", chara.name());
                let doc = caller.add_doc(chara.name(), EntryChoice::Character);
                doc.bind_property("label", &chara, "name")
                    .bidirectional()
                    .build();
                info!("Added document to doctree");
                caller.mk_chara_form(chara);
                info!("Loaded character form");
            }
        }
    }
}
