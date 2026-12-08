//! The About window (capture p-344).
//!
//! The reference's own wording, rebranded: the vendor name, the web address
//! and the telephone number are gone, and the trade-mark paragraph is kept as
//! a plain sentence.

/// The lines the window shows, in order, above the release block.
pub const HEADING: &str = "Figtree Accounting 2010 - Accountants' Edition";
pub const COPYRIGHT: &str = "Copyright 2009 Figtree Software. All rights reserved";
pub const INFO: &str = "For more information about Figtree and its various products and services, contact your Figtree dealer.";
pub const THIRD_PARTY: &str = "PORTIONS OF THIS PROGRAM, related products and services, and associated documentation were developed by third parties and are hereby acknowledged. For a complete list of copyright and trademark notices, Click here.";
pub const RELEASE: &str = "Release: Figtree Accounting 2010 - Accountants' Edition";
pub const BUILD: &str = "Build: 17.0.00.0724";
pub const SERIAL: &str = "Serial Number: <NOT REGISTERED>";
pub const INSTALLED_TAX: &str = "Installed Tax Service: 20090402";
pub const REGISTERED_TAX: &str = "Registered Tax Service: <NOT REGISTERED>";
pub const LICENSE_LINK: &str = "View the End-User License Agreement";
pub const WARNING: &str = "WARNING: This program is protected by copyright law and international treaties. Unauthorized reproduction or distribution of this program, or any portion of it, may result in severe civil and criminal penalties and will be prosecuted to the maximum extent possible under the law. To review the complete license agreement, Click here.";

/// Every line of the release block, in the order the window prints it.
pub fn release_block() -> [&'static str; 5] {
    [RELEASE, BUILD, SERIAL, INSTALLED_TAX, REGISTERED_TAX]
}

pub fn draw_about(ui: &mut egui::Ui) {
    // The reference leads with its banner artwork (p-344); that is vendor
    // imagery we do not copy, so the heading block starts straight away.
    // The window's own size comes from its template: pawlegacy.dll:111 is
    // 387 x 286 dialog units, which the shared mapping turns into 581 x 465
    // pixels at scale 1. A hand-picked width made the window a third too narrow,
    // which is why it measured at 0.65 against the capture.
    ui.set_min_width(figtree_ui::dlu_x(387, 1.0));
    ui.set_max_width(figtree_ui::dlu_x(387, 1.0));
    ui.separator();
    ui.label(egui::RichText::new(HEADING).strong());
    ui.label(egui::RichText::new(COPYRIGHT).strong());
    ui.add(egui::Label::new(INFO).wrap());
    ui.add(egui::Label::new(THIRD_PARTY).wrap());
    ui.separator();
    for line in release_block() {
        ui.label(line);
    }
    ui.separator();
    let _ = ui.link(LICENSE_LINK);
    ui.separator();
    ui.horizontal_top(|ui| {
        ui.allocate_ui_with_layout(
            egui::vec2(figtree_ui::dlu_x(230, 1.0), 0.0),
            egui::Layout::top_down(egui::Align::LEFT),
            |ui| {
                ui.add(egui::Label::new(WARNING).wrap());
            },
        );
        if ui.button("OK").clicked() {
            ui.close();
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_rebranded_about_text_names_no_vendor() {
        let all = [
            HEADING,
            COPYRIGHT,
            INFO,
            THIRD_PARTY,
            RELEASE,
            BUILD,
            SERIAL,
            INSTALLED_TAX,
            REGISTERED_TAX,
            LICENSE_LINK,
            WARNING,
        ];
        for line in all {
            for banned in ["Peachtree", "Sage", "www.", "http", "1-800"] {
                assert!(!line.contains(banned), "{line} names {banned}");
            }
        }
    }

    #[test]
    fn the_release_block_keeps_the_reference_order() {
        assert_eq!(release_block()[0], RELEASE);
        assert_eq!(release_block()[4], REGISTERED_TAX);
    }
}
