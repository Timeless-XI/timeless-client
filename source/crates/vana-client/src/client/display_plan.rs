//! Physical pixels. Never send an approximate exclusive mode to the display.
pub(super) const LABEL: [&str; 4] = ["Exclusive", "Windowed", "Borderless", "Desktop"];

pub(super) fn fit(mode: u32, size: [u32; 2], desktop: [u32; 2]) -> [u32; 2] {
    let [w, h] = desktop;
    if w == 0 || h == 0 { return size; }
    match mode {
        1 => [size[0].min(w), size[1].min(h)],
        3 => desktop,
        2 if size[0] > w || size[1] > h => desktop,
        _ => size,
    }
}

pub(super) fn exact(request: [u32; 2], desktop: [u32; 2], candidate: [u32; 2]) -> bool {
    request == candidate && request[0] <= desktop[0] && request[1] <= desktop[1]
        && request[0] > 0 && request[1] > 0
}

pub(super) fn retry(mode: u32, stage: usize, previous_normal: bool) -> bool {
    mode == 0 && previous_normal && matches!(stage, 1..=5 | 7)
}

pub(super) fn parse(s: &str) -> Option<[u32;6]> {
    let mut fields = s.split_ascii_whitespace();
    let mut plan = [0;6];
    for n in &mut plan { *n = fields.next()?.parse::<u32>().ok()?; }
    (fields.next().is_none() && plan[0] < 4 && plan[3] < 4 && plan.iter().all(|&x| x <= 65535)).then_some(plan)
}

pub(super) fn describe([m,w,h,a,x,y]: [u32;6]) -> String {
    format!(" | {} {w}x{h} to {} {x}x{y}", LABEL[m as usize], LABEL[a as usize])
}

#[derive(Clone)]
pub(super) struct Monitor {
    pub name: String,
    pub desktop: [u32; 2],
    pub exclusive: Vec<[u32;2]>,
}

impl Monitor {
    pub fn choices(&self, mode: u32, standard: &[[u32;2]]) -> Vec<[u32;2]> {
        let mut choices = match mode {
            0 => self.exclusive.clone(),
            3 => Vec::new(),
            _ => standard.to_vec(),
        };
        choices.retain(|&[x,y]| x >= 640 && y >= 480 && x <= self.desktop[0] && y <= self.desktop[1]);
        if mode != 0 || choices.is_empty() { choices.push(self.desktop); }
        choices.sort_unstable();
        choices.dedup();
        choices
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn monitor_options() {
        let screen = Monitor { name: String::new(), desktop: [2560,1080],
            exclusive: vec![[1920,1080],[1920,1080],[2560,1080],[2560,1600]] };
        let presets = [[1280,720],[3840,2160]];
        assert_eq!(screen.choices(0,&presets), vec![[1920,1080],[2560,1080]]);
        assert_eq!(screen.choices(2,&presets), vec![[1280,720],[2560,1080]]);
        assert_eq!(screen.choices(3,&presets), vec![[2560,1080]]);
    }
    #[test]
    fn ultrawide_mismatch() {
        let desk = [2560, 1080];
        assert!(!exact([2560,1600], desk, desk));
        assert!(!exact([2560,1600], desk, [2560,1600]));
        assert_eq!(fit(2, [2560,1600], desk), desk);
        assert!(exact(desk,desk,desk));
        assert!(!exact([1280,720], desk, [1280,768]));
    }
    #[test]
    fn desktop_matrix() {
        for desk in [[800,600],[1280,720],[1080,1920],[1920,1080],[2560,1080],[3440,1440],[3840,2160],[5120,1440],[7680,4320]] {
            for w in [320,800,1280,1366,1920,2560,3440,3840,5120,7680,16384] {
                for h in [320,600,720,768,800,1080,1440,1600,2160,4320,16384] {
                    for mode in 1..=3 {
                        let [x,y] = fit(mode,[w,h],desk);
                        assert!(x > 0 && y > 0 && x <= desk[0] && y <= desk[1]);
                        if mode == 3 { assert_eq!([x,y],desk); }
                    }
                }
            }
        }
    }
    #[test]
    fn only_recover_exclusive_graphics() {
        for stage in 0..8 {
            assert_eq!(retry(0,stage,true), stage != 0 && stage != 6);
            assert!(!retry(2,stage,true));
            assert!(!retry(0,stage,false));
        }
    }
}
