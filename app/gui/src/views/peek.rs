//! The phone's pagers: while a swipe brings a neighbouring tab in beside the one shown, that
//! tab is built here into `side`, a second window's `Api`, by the code that builds it for
//! the page itself. The desktop interface has no pagers and is built without this.

use super::*;

/// Tab `tab` of `page`, a page beside the one shown when it is another one.
pub fn peek(ui: &AppWindow, side: &AppWindow, st: &State, page: &str, tab: i32) {
    if !st.doc.as_ref().is_some_and(|d| d.save.slot_used(st.slot)) {
        return;
    }
    // what its tabs share (filters, summaries), as when it is the page
    if ui.global::<Api>().get_page().as_str() != page {
        build_page(ui, st, page);
    }
    let api = side.global::<Api>();
    api.set_page(page.into());
    let t = tab.max(0) as usize;
    match page {
        "items" => {
            items_page::peek_items(side, st, t);
            api.set_item_store(tab);
        }
        "equipment" => {
            equipment_page::peek_equipment(side, st, t);
            api.set_equip_owner(tab);
        }
        "quests" => {
            quests::peek_quests(side, st, t);
            api.set_quest_tab(tab);
        }
        "collections" => {
            collections::peek_collections(side, st, t);
            api.set_collection_tab(tab);
        }
        "palicoes" => {
            palicoes::peek_palicoes(side, st, t);
            api.set_palico_tab(tab);
        }
        "options" => {
            options_ui::peek_options(side, st, t);
            api.set_option_tab(tab);
        }
        "cards" => {
            cards_ui::peek_cards(side, st, t);
            api.set_card_tab(tab);
        }
        _ => {}
    }
}
