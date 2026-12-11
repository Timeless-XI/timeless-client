//! Timeless XI: Artisan's crafting storage as the master inventory shows it (modern/master.rs: read-only counts in
//! dashed tags, in:artisan, the Crafting bag). The server's Timeless Artisan feed (the timeless_artisan module) sends
//! the storage list to the Artisan mod in "TA1|" lines: B|st starts it, S|<owner>|id:q.id:q... lines carry it (owner
//! 1 the character's own, 0 the shared one), Z|st ends it. The lines are only read here; they stay for the mod.

use std::collections::HashMap;

pub const MARK: &str = "TA1|";

/// The list being received.
#[derive(Default)]
pub struct Feed {
    pending: Option<HashMap<u16, u32>>,
}

/// One "TA1|" line: the counts once a storage list is complete.
pub fn line(feed: &mut Feed, text: &str) -> Option<HashMap<u16, u32>> {
    let body = &text[text.find(MARK)? + MARK.len()..];
    let body: String = body.chars().filter(|c| !c.is_control()).collect();
    let (kind, rest) = body.split_once('|').unwrap_or((body.as_str(), ""));
    match kind {
        "B" if rest.trim() == "st" => feed.pending = Some(HashMap::new()),
        "S" => {
            if let Some(p) = feed.pending.as_mut() {
                let list = rest.split_once('|').map_or(rest, |(_, l)| l);
                for pair in list.split('.') {
                    if let Some((id, q)) = pair.split_once(':')
                        && let (Ok(id), Ok(q)) = (id.trim().parse::<u16>(), q.trim().parse::<u32>())
                    {
                        *p.entry(id).or_insert(0) += q;
                    }
                }
            }
        }
        "Z" if rest.trim() == "st" => return feed.pending.take(),
        _ => {}
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_storage_list() {
        let mut f = Feed::default();
        assert!(line(&mut f, "TA1|B|st").is_none());
        assert!(line(&mut f, "TA1|S|0|4096:340.4097:96").is_none());
        assert!(line(&mut f, "TA1|S|1|4096:10").is_none());
        let got = line(&mut f, "TA1|Z|st").unwrap();
        assert_eq!(got.get(&4096), Some(&350));
        assert_eq!(got.get(&4097), Some(&96));
        // Other lists are not storage.
        assert!(line(&mut f, "TA1|B|gd").is_none());
        assert!(line(&mut f, "TA1|Z|gd").is_none());
    }
}
