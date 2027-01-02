use gtk::glib::{Variant, object::ObjectExt};
use tracing::{error, info};

use crate::{dialogs::choice::EntryChoice, utils::FoundryAction, window::FoundryWindow};

pub const ADDCHAPTER_ACTION: &'static str = "addchapter";
pub struct AddChapterAction;

impl FoundryAction<FoundryWindow> for AddChapterAction {
    fn name(&self) -> &'static str {
        ADDCHAPTER_ACTION
    }

    fn handle(&self, caller: &FoundryWindow, _: &str, _: Option<&Variant>) {
        match caller
            .project()
            .campaign()
            .add_chapter(format!("unnamed-{}", caller.project().get_ct()))
        {
            Err(why) => error!("Couldn't create chapter: {:?}", why),
            Ok(chapter) => {
                info!("Created character {}", chapter.title());
                let doc = caller.add_doc(chapter.title(), EntryChoice::Chapter);
                doc.bind_property("label", &chapter, "title")
                    .bidirectional()
                    .build();
                info!("Added document to doctree");
                caller.mk_chapter_form(chapter);
                info!("Loaded chapter form");
            }
        }
    }
}
