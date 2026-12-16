use std::{fs::File, io::Write};

use gtk::glib::Variant;
use serde_json::{json, to_string};
use stag::dto::CampaignDTO;
use tracing::{error, info};

use crate::{utils::FoundryAction, window::FoundryWindow};

pub const SAVE_ACT_NAME: &'static str = "win.save";
pub struct SaveAction;

impl FoundryAction<FoundryWindow> for SaveAction {
    fn name(&self) -> &'static str {
        SAVE_ACT_NAME
    }

    fn handle(&self, caller: &FoundryWindow, _: &str, _: Option<&Variant>) {
        if caller.project().path() == String::default()
            || caller.project().name() == String::default()
        {
            error!("Cannot save a project with no path nor name");
            return;
        }
        // fetch project file
        let proj = caller.project().clone();
        let mut file = match File::create(proj.filepath()) {
            Ok(file) => file,
            Err(why) => {
                error!("Could not open file {}: {:?}", proj.filepath(), why);
                return;
            }
        };
        info!("Loaded project file");
        // write project
        match file.write_all(
            to_string(&json!(CampaignDTO::from(&proj.campaign())))
                .unwrap_or_default()
                .as_bytes(),
        ) {
            Ok(()) => info!("Saved project file"),
            Err(why) => error!("Could not save project: {:?}", why),
        }
    }
}
