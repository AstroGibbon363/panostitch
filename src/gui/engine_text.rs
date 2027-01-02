//! The engines' messages (progress, errors, why a frame was left out or two
//! photos were not linked) come in English, as the command line shows them; the window shows
//! them translated. Each message is matched against the templates below ({}
//! stands for a value); a value that is itself a message is translated too.

use super::i18n::{fill, tr, tr_dyn};

/// The engine's messages, as templates.
const TEMPLATES: &[&str] = &[
    "Too little flat overlap to measure ({} points).", // tr
    "alignment failed: {}", // tr
    "too few stars", // tr
    "star patterns do not agree", // tr
    // (the longer one first: "only {} stars match" would read "7 distinct" as its value)
    "only {} distinct stars match", // tr
    "only {} stars match", // tr
    "no matching star patterns", // tr
    "implausible alignment (local scale {})", // tr
    "few stars ({}, typical {}) – clouds?", // tr
    "elongated stars ({}, typical {}) – shake / trailing?", // tr
    "dim stars ({} % of the base image) – clouds, haze or dew?", // tr
    "blurred stars (FWHM {} px, typical {})", // tr
    "no gap filling before this frame: {}", // tr
    "No light frames to stack.", // tr
    "No output file.", // tr
    "Select best pixels and Freeze ground need at least 4 light frames.", // tr
    "Freeze ground needs a sky region (boundary line, gradient or irregular mask).", // tr
    "Freeze ground keeps the foreground still, but the sky region is All sky (no foreground): use Select best pixels.", // tr
    "A foreground image needs a sky region with a foreground (boundary line, gradient, irregular mask or automatic).", // tr
    "The foreground image is {}×{}, not the shape of the light frames ({}×{}).", // tr
    "The flat frames do not have the size of the light frames.", // tr
    "The dark / bias frames do not have the size of the light frames.", // tr
    "{} is {}×{}, the base image {}×{}.", // tr
    "{} is {}×{}, not {}×{}.", // tr
    "Cannot size the frame file: {}", // tr
    "Cannot reserve {} of disk space in {}: {}", // tr
    "Cannot map the frame file: {}", // tr
    "Cannot create the frame file {}: {}", // tr
    "Loading the base image {}…", // tr
    "Loading, calibrating, aligning: {}/{}", // tr
    "Loaded {} frames.", // tr
    "Measuring the star motion between frames…", // tr
    "Correcting distortion ({})…", // tr
    "Loading the foreground image…", // tr
    "Writing aligned frame {}/{}", // tr
    "Time-lapse frame {}/{}…", // tr
    "Post-processing…", // tr
    "Saving {}…", // tr
    "Combining: {} %", // tr
    "Master bias: {}/{} {}", // tr
    "Master dark: {}/{} {}", // tr
    "Master flat: {}/{} {}", // tr
    "Master flat dark: {}/{} {}", // tr
    // Lights of several filters (stacked filter by filter, then combined).
    "Filter {} ({}/{}): {}", // tr
    "Combining the filters…", // tr
    "{} light frame(s) have no filter, among frames of {}: set their filter.", // tr
    "Lights of several filters are combined into one image: star trails, time-lapse and Align only work with one filter.", // tr
    "No stacks to combine.", // tr
    "Two stacks are marked {}: each filter once.", // tr
    "Finding the stars of {}…", // tr
    "Too few stars in the {} stack ({}) to align the others to it.", // tr
    "Aligning {} to {}…", // tr
    "{} could not be aligned to {}: {}", // tr
    "{} aligned to {}: {} stars, error {} px", // tr
    "Cut to the common area: {}×{} of {}×{} px", // tr
    "The stacks do not overlap.", // tr
    "The stacks overlap in only {} % of the frame: are they of the same object?", // tr
    "A palette code has three letters (red, green, blue), e.g. SHO; \"{}\" has {}.", // tr
    "\"{}\" is not a filter letter (L, R, G, B, H, O, S).", // tr
    "Nothing goes into {}.", // tr
    "The palette needs a {} stack.", // tr
    "{} needs a {} stack.", // tr
    // Panorama: why two photos were not linked.
    "only {} inliers (need {})", // tr
    "{} inliers of {} matches in the overlap is too few to be a real overlap", // tr
    "the transform folds or strongly distorts the image", // tr
    "Only {} matches; need ≥ {}. Images may not overlap enough.", // tr
    "RANSAC found only {} inliers; images may not overlap.", // tr
    "RANSAC refit lost its inliers", // tr
    "degenerate homography", // tr
    "degenerate points", // tr
    "only {} of {} stars in the overlap match", // tr
    "the {} matching stars lie too close together", // tr
    // Files, the timelapse, vignetting and the star catalogue (issue #15: these were shown in English).
    "File not found: {}", // tr
    "No such file or directory (os error {})", // tr
    "Permission denied (os error {})", // tr
    "No space left on device (os error {})", // tr
    "Could not decode {}:\n{}", // tr
    "RAW decoder {} ({}) is not available.", // tr
    "the FITS file is damaged or incomplete ({})", // tr
    "{} is tile-compressed (.fz); decompress it first (e.g. with funpack).", // tr
    "{} contains no image.", // tr
    "{} is not an XISF file.", // tr
    "the image data is incomplete.", // tr
    "damaged image geometry.", // tr
    "only 2-D images are supported.", // tr
    "sample format {} is not supported.", // tr
    "{} image data is not supported (only attachments).", // tr
    "XISF compression “{}” is not supported.", // tr
    "The folder {} does not exist: choose another place to save.", // tr
    "Cannot save into {}: {}. Choose another folder.", // tr
    "{} is a folder: add a file name.", // tr
    "Cannot save {}: {}", // tr
    "Frame {} ({}) has a different size from the first frame.", // tr
    "Frame {} ({}): {}", // tr
    "No frames: add them first.", // tr
    "Every frame is left out: use at least one.", // tr
    "Choose where to save the video.", // tr
    "Cannot start ffmpeg ({}): {}", // tr
    "Cannot write a temporary file in {}: {}", // tr
    "Cannot write {}: {}", // tr
    "ffmpeg failed: {}", // tr
    "ffmpeg stopped: {}", // tr
    "ffmpeg stopped", // tr
    "No frame was made.", // tr
    "The frame is not in the list.", // tr
    "The frame could not be cleaned up.", // tr
    "{} is not a timelapse project.", // tr
    "Reading frame 1 of {}", // tr
    "Measuring brightness and colour: frame {} of {}", // tr
    "Looking for hot pixels: frame {} of {}", // tr
    "Frame {} of {}", // tr
    "Playing back", // tr
    "Finishing the file", // tr
    "Needs two or more matched photos.", // tr
    "The fit failed.", // tr
    "The overlaps do not show a plausible vignetting (moving clouds or light?).", // tr
    "only {} stars found", // tr
    "only {} stars identified", // tr
    "no match with the star catalogue (best {} of {} stars)", // tr
    "no match with the star catalogue ({} of {} stars close, {} px)", // tr
    "the fit did not converge", // tr
    "Cannot read {}: {}", // tr
];

/// Values of `msg` read with `template` (pieces between the {} in order; the
/// last piece ends the message), or None when it does not fit.
fn read(template: &str, msg: &str) -> Option<Vec<String>> {
    let pieces: Vec<&str> = template.split("{}").collect();
    let mut rest = msg.strip_prefix(pieces[0])?;
    let mut vals = Vec::new();
    for (k, p) in pieces.iter().enumerate().skip(1) {
        let last = k == pieces.len() - 1;
        let at = if last {
            if p.is_empty() { rest.len() } else { rest.strip_suffix(p).map(|r| r.len())? }
        } else {
            rest.find(p).filter(|_| !p.is_empty())?
        };
        vals.push(rest[..at].to_string());
        rest = &rest[at + p.len()..];
    }
    rest.is_empty().then_some(vals)
}

/// An engine message in the window's language (as it came when no template fits).
pub fn tr_msg(msg: &str) -> String {
    for &t in TEMPLATES {
        if let Some(vals) = read(t, msg) {
            let vals: Vec<String> = vals.iter().map(|v| tr_msg(v)).collect();
            let args: Vec<&dyn std::fmt::Display> = vals.iter().map(|v| v as &dyn std::fmt::Display).collect();
            return fill(tr(t), &args);
        }
    }
    // A value of a message (a mode's name such as "Lens") may be in the table on its own.
    if let Some(t) = tr_dyn(msg) {
        return t.to_string();
    }
    // "<file>: <message>", "<filter>: <message>".
    if let Some((head, rest)) = msg.split_once(": ") {
        return format!("{head}: {}", tr_msg(rest));
    }
    msg.to_string()
}

#[cfg(test)]
mod tests {
    use super::read;

    #[test]
    fn templates_read_their_values() {
        assert_eq!(read("alignment failed: {}", "alignment failed: only 3 distinct stars match"), Some(vec!["only 3 distinct stars match".to_string()]));
        assert_eq!(read("only {} stars match", "only 7 stars match"), Some(vec!["7".to_string()]));
        assert_eq!(read("{} is {}×{}, not {}×{}.", "a.tif is 10×20, not 30×40."), Some(vec!["a.tif", "10", "20", "30", "40"].into_iter().map(String::from).collect()));
        assert_eq!(read("Combining: {} %", "Combining: 40 %"), Some(vec!["40".to_string()]));
    }
}
