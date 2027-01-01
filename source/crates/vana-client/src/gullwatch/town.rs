//! A single register drives placement, interaction distance, map labels, and the route tests.
use super::islands::*;
use glam::{Vec3, vec3};
use std::f32::consts::PI;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Id {
    Mara,
    Oriel,
    Chimes,
    Skipping,
    Scribe,
    Horizon,
    Listener,
    Lio,
    Linn,
    Rill,
    Exchange,
    Goods,
    Tools,
    Mender,
    Mog,
    Inn,
    Cook,
    Gardener,
    Keeper,
    Courier,
    Angler,
    Board,
    Glass,
    Gate,
    Return,
    Wick,
    Shell,
    Leaf,
    Bell,
    Pier,
    Seat,
    Hero,
    Pilot,
    Mother,
    Postal,
    Sera,
    Worker,
    Clerk,
    Sand(usize),
    Transit,
    Atlas,
    Relief,
}
use Id::*;
#[derive(Clone)]
pub struct Point {
    pub id: Id,
    pub title: &'static str,
    pub role: &'static str,
    pub p: Vec3,
    pub radius: f32,
    pub person: Option<(f32, u8, u16, u16)>,
}
pub const DISTRICTS: [(&str, Vec3, f32); 12] = [
    ("Lantern Quay", QUAY, 12.),
    ("Founders' Green", GREEN, 20.),
    ("Keeper's Rise", RISE, 14.),
    ("Hearthmarket", MARKET, 14.),
    ("Starfall Garden", GARDEN, 14.),
    ("The Returning Tide", TIDE, PROMENADE),
    ("The Last Letter", LETTER, PROMENADE),
    ("Whispering Hollow", HOLLOW, 9.),
    ("The Far Step", MEADOW, 9.),
    ("Everglass Observatory", OBS, 17.),
    ("Sunfall Court", COURT, 10.9),
    ("Lily Reach", POND, 10.9),
];
/// Return a path with the fewest crossings. Include both ends, even the Quay gate.
#[cfg(test)]
pub fn path_between(start: usize, end: usize) -> Vec<usize> {
    let mut back = [usize::MAX; DISTRICTS.len()];
    back[start] = start;
    let mut queue = std::collections::VecDeque::from([start]);
    while let Some(i) = queue.pop_front() {
        if i == end {
            break;
        }
        for (a, b) in super::islands::crossings() {
            let j = if a == i {
                b
            } else if b == i {
                a
            } else {
                continue;
            };
            if back[j] == usize::MAX {
                back[j] = i;
                queue.push_back(j)
            }
        }
    }
    if back[end] == usize::MAX {
        return vec![start];
    }
    let mut path = vec![end];
    let mut i = end;
    while i != start {
        i = back[i];
        path.push(i);
    }
    path.reverse();
    path
}
#[cfg(test)]
pub fn district(p: Vec3) -> usize {
    DISTRICTS
        .iter()
        .enumerate()
        .min_by(|(_, a), (_, b)| (p.distance(a.1) - a.2).total_cmp(&(p.distance(b.1) - b.2)))
        .unwrap()
        .0
}
pub const SANDS: [(&str, &str); 12] = [
    ("The Crown", "Reach Rank 10 in a nation. A crown is made of all the names one learns on the way home."),
    ("The Ancients", "Complete Rise of the Zilart. A city outlives its builders. What does it owe them?"),
    ("The Chains", "Complete Chains of Promathia. Some knots only loosen when many hands pull together."),
    ("The Empire", "Complete Treasures of Aht Urhgan. Carry the scents and stories of a distant port home."),
    ("The Relic", "Gather a full set of artifact armour for one job. Learn whose footsteps came before yours."),
    ("The Threshold", "Complete a Limbus expedition. Even the edge of the world has another side."),
    ("The Dream", "Clear the four city Dynamis battles. A city is worth saving even in dreams."),
    ("The Heavens", "Defeat Kirin or a great adversary of Sea. The heavens keep a record of every footfall."),
    ("The Artisan", "Reach 100 in a craft. The hand remembers what the mind forgets."),
    ("The Depths", "Reach Fishing 100 or land an Elder fish. Some lessons demand a very long silence."),
    ("The Horizon", "Collect the era's maps and visit every outpost. Leave the paths passable for those who follow."),
    (
        "The Guiding Hand",
        "The Keeper's Debt. Help other adventurers through their first victories at a fitting level. Companions cannot fill this glass.",
    ),
];
pub fn points() -> Vec<Point> {
    let mut v = Vec::new();
    let mut person = |id, title, role, p, yaw, race, face, set| {
        v.push(Point { id, title, role, p, radius: 3.9, person: Some((yaw, race, face, set)) })
    };
    // The first eight are keepers. Only original NPCs get the in-memory filter.
    person(Mara, "Maera", "Keeper of Arrivals", vec3(-2.6, 0., -34.), 2.7, 7, 4, 18);
    person(Oriel, "Oriel", "Keeper of the Glass", OBS + vec3(-2.7, 0., -8.2), 2.2, 4, 6, 38);
    person(Keeper, "Iorin", "Keeper of the Beacon", RISE + vec3(-1.9, 0., -5.7), 2.6, 5, 2, 43);
    person(Chimes, "Copper Palm", "Timekeeper   /   Sunfall Chimes", COURT + vec3(1.19, 0., -2.61), 0.73, 8, 7, 28);
    person(Skipping, "Kekeli", "Timekeeper   /   Lily Skip", POND + vec3(-4.71, 0.035, -1.06), -0.71, 6, 4, 44);
    person(Scribe, "Nara", "Timekeeper of Names", GREEN + vec3(-6.11, 0., -7.67), 1.42, 2, 2, 31);
    person(Horizon, "Avelain", "Timekeeper of Horizons", MEADOW + vec3(-2.19, 0., 2.03), 1.93, 3, 5, 33);
    person(Listener, "Tem", "Timekeeper of Rain", GARDEN + vec3(-2.98, 0., 1.48), 2.61, 1, 5, 45);
    person(Lio, "Lio", "Lamplighter", GREEN + vec3(2.3, 0., -8.), -1.5, 5, 1, 12);
    person(Linn, "Linnet", "Letter carrier", LETTER + vec3(0.8, 0., -1.5), -1.68, 2, 7, 10);
    person(Rill, "Rill", "Watchmaker", HOLLOW + vec3(-1.8, 0., -2.6), 0.26, 8, 2, 17);
    person(Exchange, "Varel", "Auction House", MARKET + vec3(-7., 0., 0.), 1.57, 3, 2, 21);
    person(Goods, "Nemi", "Provisions", MARKET + vec3(-2., 0., -7.3), 0., 6, 4, 8);
    person(Tools, "Dagan", "Tools and tackle", MARKET + vec3(1.7, 0., 7.1), PI, 8, 5, 14);
    person(Mender, "Cira", "Cloth and dyes", MARKET + vec3(-5.1, 0., 5.7), 2.48, 2, 5, 16);
    person(Mog, "Luni", "Parcel and storage desk", MARKET + vec3(-5.5, 0., -5.15), 0.79, 6, 1, 15);
    person(Inn, "Aven", "Innkeeper", TIDE + vec3(-2.15, 0., -1.2), 1.1, 1, 6, 19);
    person(Cook, "Tove", "Feast cook", TIDE + vec3(-3.38, 0., 2.8), 2.15, 7, 7, 43);
    person(Gardener, "Eila", "Seed keeper", GARDEN + vec3(3.45, 0., -2.), -1.6, 4, 2, 45);
    person(Courier, "Alwin", "Meadow surveyor", MEADOW + vec3(1., 0., -1.9), 2.9, 1, 5, 44);
    person(Angler, "Oru", "Skyfisher", QUAY + vec3(7.8, 0., -3.3), -1.7, 5, 7, 46);
    person(Pilot, "Tallis", "Sky courier", QUAY + vec3(-7.54, 0., -1.2), 1.35, 3, 3, 47);
    person(Sera, "Sera", "Fishmonger", GREEN + vec3(9.18, 0., -3.69), -1.25, 2, 2, 42);
    person(Worker, "Dorn", "Stevedore", GREEN + vec3(-9.472, 0., 1.72), 0.28, 8, 1, 49);
    person(Clerk, "Pimimi", "Freight clerk", GREEN + vec3(-8.741, 0., 3.838), 3.47, 6, 7, 34);
    let mut object = |id, title, role, p, radius| v.push(Point { id, title, role, p, radius, person: None });
    object(Board, "Keeper's Call", "Open requests", GREEN + vec3(-7.7, 0., -6.8), 3.5);
    object(Mother, "Mothercrystal", "Home point", GREEN, 5.73);
    object(Glass, "The Everglass", "The Twelve Sands", OBS, 6.1);
    object(Transit, "Meridian telescope", "Look through the eyepiece", super::study::TRANSIT, 3.31);
    object(Relief, "The returning lights", "See the places you remember", super::gazetteer::stand(), 2.938);
    object(Atlas, "Star chart", "Study the Twelve Sands", super::study::TABLE, 2.68);
    object(Gate, "Gullwatch Point", "Cross the glass", OBS + Vec3::Z * 13., 3.55);
    object(Return, "Everglass Observatory", "Cross the glass", QUAY - Vec3::Z * 7.9, 3.45);
    object(Wick, "The third lantern", "Examine", RISE + vec3(3.8, 0., -6.25), 3.35);
    object(Shell, "A stone ear", "Listen", HOLLOW + vec3(1.75, 0., 1.15), 3.1);
    object(Leaf, "An empty bed", "Examine", GARDEN + vec3(-1.25, 0., 4.8), 2.9);
    object(Bell, "The dinner bell", "Ring", TIDE + vec3(3.4, 0., -2.9), 2.9);
    object(Pier, "The sky pool", "Cast a line", QUAY + vec3(9.8, 0., -0.6), 2.8);
    object(Seat, "A spare place", "Take a moment", LETTER + vec3(-1.45, 0., 4.1), 3.);
    object(Postal, "A stack of postcards", "Write home", LETTER + vec3(-4.95, 0., 0.84), 2.65);
    object(Hero, "The first promise", "Read the inscription", GREEN + vec3(7.7, 0., 6.8), 3.);
    for (i, &(name, _)) in SANDS.iter().enumerate() {
        let a = super::mesh::circle(i, 12) + PI / 12.;
        object(Sand(i), name, "Read the glass", OBS + super::mesh::rad(a) * 11.6, 2.7);
    }
    v
}
