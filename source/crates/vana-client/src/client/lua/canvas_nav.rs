//! Optional directional stops for custom-drawn mod controls, in canvas units.
#[derive(Clone, Debug, PartialEq)]
pub struct Target {
    pub key: String,
    pub rect: [f32; 4],
    pub tip: String,
}

impl Target {
    pub fn center(&self) -> (f32, f32) {
        let [x, y, w, h] = self.rect;
        (x + w * 0.5, y + h * 0.5)
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Nav {
    targets: Vec<Target>,
    parent: Option<String>,
    at: usize,
}

impl Nav {
    pub fn current(&self) -> Option<&Target> {
        self.targets.get(self.at)
    }

    pub fn replace(&mut self, targets: Vec<Target>) {
        // A material sheet replaces the list in-place. Never inherit a Craft
        // button from a numeric index on the old page.
        let was_sheet = self.has_action("return");
        let sheet = targets.iter().any(|t| t.key=="return");
        if sheet != was_sheet {
            if sheet {
                self.parent=self.current().map(|t|t.key.clone());
                self.at=targets.iter().position(|t|t.key=="take0").unwrap_or(0);
            }else{
                self.at=self.parent.take().and_then(|key|targets.iter().position(|t|t.key==key))
                    .or_else(||targets.iter().position(|t|t.key.starts_with("stock"))).unwrap_or(0);
            }
            self.targets=targets;
            return;
        }
        // Preserve the action across hover redraws and asynchronous storage changes.
        self.at = self
            .current()
            .and_then(|old| {
                targets.iter().position(|t| t.key == old.key).or_else(|| {
                    // Storage refreshes can add a bulk action above the selected
                    // material. Prefer its other action over a different item.
                    let counterpart = old
                        .key
                        .strip_prefix("wd")
                        .map(|id| format!("dp{id}"))
                        .or_else(|| old.key.strip_prefix("dp").map(|id| format!("wd{id}")))?;
                    targets.iter().position(|t| t.key == counterpart)
                })
            })
            .unwrap_or_else(|| self.at.min(targets.len().saturating_sub(1)));
        self.targets = targets;
    }

    pub fn has_action(&self,key:&str)->bool { self.targets.iter().any(|t|t.key==key) }

    pub fn enter(&mut self, down: bool) {
        self.at = if down { 0 } else { self.targets.len().saturating_sub(1) };
    }

    pub fn step(&mut self, vertical: bool, positive: bool) -> bool {
        let Some(start) = self.current() else { return false };
        let (x, y) = start.center();
        let mut best = None;
        let mut score = (f32::INFINITY, f32::INFINITY);
        for (i, t) in self.targets.iter().enumerate() {
            let (tx, ty) = t.center();
            // Inset icons and their enclosing recipe share a row.
            let same = (ty - y).abs() < start.rect[3].min(t.rect[3]) * 0.5;
            if same == vertical {
                continue;
            }
            let delta = if vertical { ty - y } else { tx - x };
            if delta == 0.0 || (delta > 0.0) != positive {
                continue;
            }
            let distance = (delta.abs(), (tx - x).abs());
            if best.is_none()
                || (vertical && (distance.0 - score.0).abs() <= 6.0 && distance.1 < score.1)
                || distance.0 + if vertical { 6.0 } else { 0.0 } < score.0
            {
                score = distance;
                best = Some(i);
            }
        }
        if let Some(i) = best {
            self.at = i;
            true
        } else {
            false
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn target(key: &str, x: f32, y: f32, w: f32, h: f32) -> Target {
        Target { key: key.into(), rect: [x, y, w, h], tip: String::new() }
    }

    #[test]
    fn vertical_keeps_action_and_horizontal_stays_on_row() {
        let mut nav = Nav::default();
        nav.replace(vec![
            target("group", 0., 0., 660., 26.),
            target("withdraw", 500., 31., 76., 20.),
            target("deposit", 580., 31., 76., 20.),
            target("withdraw2", 500., 59., 76., 20.),
            target("deposit2", 580., 59., 76., 20.),
        ]);
        assert!(!nav.step(true, false));
        assert!(nav.step(true, true));
        assert!(nav.step(false, true));
        assert!(!nav.step(false, true));
        assert!(nav.step(true, true));
        assert_eq!(nav.current().unwrap().key, "deposit2");
        assert!(!nav.step(true, true));
        nav.replace(vec![nav.targets[4].clone(), nav.targets[0].clone()]);
        assert_eq!(nav.current().unwrap().key, "deposit2");
        nav.replace(vec![]);
        assert!(nav.current().is_none());
    }

    #[test]
    fn transfer_refresh_follows_the_same_material() {
        let mut nav = Nav::default();
        nav.replace(vec![target("dp4098", 580., 60., 76., 20.)]);
        nav.replace(vec![target("wa", 150., 0., 150., 20.), target("wd4098", 500., 60., 76., 20.)]);
        assert_eq!(nav.current().unwrap().key, "wd4098");
    }

    #[test]
    fn sheet_focus_returns_to_same_item() {
        let mut n=Nav::default();
        let old=vec![target("grp",0.,0.,100.,20.),target("wd641",0.,28.,85.,20.)];
        n.replace(old.clone());
        n.step(true,true);
        n.replace(vec![target("return",0.,0.,100.,22.),target("pin",112.,0.,85.,22.),target("take0",0.,28.,85.,22.)]);
        assert_eq!(n.current().unwrap().key,"take0");
        n.replace(old);
        assert_eq!(n.current().unwrap().key,"wd641");
    }

    #[test]
    fn star_recipe_and_craft_are_distinct() {
        let mut nav = Nav::default();
        nav.replace(vec![
            target("recipe", 0., 0., 576., 28.),
            target("star", 6., 6., 16., 16.),
            target("craft", 580., 3., 74., 22.),
        ]);
        assert!(nav.step(false, false));
        assert_eq!(nav.current().unwrap().key, "star");
        assert!(nav.step(false, true));
        assert_eq!(nav.current().unwrap().key, "recipe");
        assert!(nav.step(false, true));
        assert_eq!(nav.current().unwrap().key, "craft");
        assert!(!nav.step(true, false));
    }
}
