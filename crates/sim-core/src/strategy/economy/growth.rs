//! Where growth comes from. Output per worker rises only when somebody pays for better tools or a
//! better method, and each country keeps an account of what its output grew from.
use super::*;

/// Thousandths of the cost of the same output in new buildings that tools cost which research at
/// home has worked out already. Authored.
const WORKED_OUT: i64 = 700;
/// What investors expect at least, in ten-thousandths a year. Authored.
pub(super) const HURDLE: i64 = 200;
/// Thousandths of a building's worth that a second line or a step of automation costs. Authored.
const REFIT: i64 = 250;
/// Extra return, in ten-thousandths a year, that lenders ask of the poorest countries. Authored, below
/// the 6.25 points that the bonds of emerging markets paid above American ones in the middle of 2000.
const DISTRUST: i64 = 500;
/// Weeks of lending abroad that savers keep in the pool. As many as it opens with at least.
pub(super) const LENT_WEEKS: i64 = ECO_POOL_WEEKS / 2;
/// Thousandths of the wages saved by better tools that owners expect to keep. Authored.
const BEFORE_PAY: i64 = 250;
/// Thousandths by which a new machine beats the worn-out one it replaces, where all that the leaders
/// know can be copied. Authored.
const NEWER: i64 = 150;
/// Thousandths by which new plant beats what stands in a country that can copy all that the leaders
/// know. Authored.
const FRESH: i64 = 4000;
/// What people have to learn in a year, from new tools and plant and as newcomers, in hundredths of a
/// per cent of output: as much as they take in with ease, and the most, beyond which nothing more can
/// be copied. Authored.
const LEARNED_EASILY: i64 = 100;
const LEARNED_MOST: i64 = 2200;
/// The same in an ordinary year before the campaign. Authored.
const ORDINARY: i64 = 1300;
/// What a new hand has to learn, in hundredths of what it takes to double the output of an old one.
/// Teachers lose time as well. Authored.
const NEWCOMERS: i64 = 450;
/// Yearly output of a worker, in dollars, at which a country can use half of what it might copy.
/// Catching up is slowest for those who are furthest behind: Benhabib and Spiegel, "Human Capital
/// and Technology Diffusion" (2005). The figure is authored.
const FOOTING: i64 = 200;
/// Per cent of the part of profits that owners put back which follows from the habit of 2000. What
/// buildings earn moves the rest. Authored.
const HABIT: i64 = 90;
const QUARTER: u32 = 12;
/// What owners ask of a building a year after wear, in ten-thousandths of its cost.
const ASKED: i64 = 350;
/// Years that the account goes back.
const KEPT: usize = 40;

/// What output grew from in one year, in hundredths of a percent of the output before it.
#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct EcoGrowthYear {
    pub all: i32,
    /// More people at work.
    pub people: i32,
    /// More buildings, beyond what the new workers alone would have needed.
    pub capacity: i32,
    /// Better tools and methods that owners paid for.
    pub methods: i32,
    /// The rest: how full buildings are, what they lack, prices of public work, harvests.
    pub usage: i32,
    /// People who took up paid work, against those who had it. They explain no output here, but
    /// they have everything to learn.
    #[serde(default)]
    pub newcomers: i32,
}
/// The account of the running year, in weekly dollars at base prices, and the years before.
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct EcoGrowth {
    real: i64,
    workers: i64,
    #[serde(default)]
    hired: i64,
    capacity: i64,
    methods: i64,
    /// Weeks since the last year was closed.
    #[serde(default)]
    weeks: i64,
    pub years: Vec<EcoGrowthYear>,
}
impl EcoGrowth {
    fn close(&mut self, real: i64, workers: i64, hired: i64) {
        if self.real > 0 {
            let part = |v: i64| eco_part(v, ECO_ONE, self.real) as i32;
            let all = part(real - self.real);
            let people = eco_part(workers - self.workers, ECO_ONE, self.workers.max(1)) as i32;
            let (built, methods) = (part(self.capacity), part(self.methods));
            self.years.push(EcoGrowthYear {
                all,
                people,
                capacity: built - people,
                methods,
                usage: all - built - methods,
                newcomers: if self.hired > 0 {
                    eco_part(hired - self.hired, ECO_ONE, self.hired) as i32
                } else {
                    0
                },
            });
            if self.years.len() > KEPT {
                self.years.remove(0);
            }
        }
        (self.real, self.workers, self.hired) = (real, workers, hired);
        (self.capacity, self.methods, self.weeks) = (0, 0, 0);
    }
    /// Count people in paid work with another country from now on.
    pub(super) fn hand_over(&mut self, to: &mut Self, hired: i64) {
        let hired = hired.min(self.hired);
        self.hired -= hired;
        // A new country has no account yet.
        if to.hired > 0 {
            to.hired += hired;
        }
    }
    pub(super) fn week(&mut self) {
        self.weeks += 1;
    }
    /// What people had to learn in the last three years, by the year, in the unit of [`LEARNED_MOST`].
    /// The running year counts as far as it has come, and the third year back for the rest. Years
    /// before the campaign were ordinary ones.
    fn learned(&self, hired: i64) -> i64 {
        let new = |hands: i64| hands.clamp(0, 1000) * NEWCOMERS / 100;
        let year = |back: usize| {
            let known = self.years.iter().rev().nth(back);
            known.map_or(ORDINARY, |y| {
                i64::from(y.methods) + new(i64::from(y.newcomers))
            })
        };
        let joined = match self.hired {
            0 => 0,
            then => new(eco_part(hired - then, ECO_ONE, then)),
        };
        let running = eco_part(self.methods, ECO_ONE, self.real.max(1)).min(LEARNED_MOST * 3);
        let left = (ECO_WEEKS - self.weeks).clamp(0, ECO_WEEKS);
        (running * i64::from(self.real > 0)
            + joined
            + year(0)
            + year(1)
            + year(2) * left / ECO_WEEKS)
            / 3
    }
}
impl EcoBuilding {
    /// Weekly value added at base prices when every post is filled and everything is sold.
    fn potential(&self) -> i64 {
        let r = self.recipe();
        let full = if self.info().public() {
            eco_part(r.pay * ECO_WEEKS, self.wage, 100) / ECO_WEEKS
        } else {
            eco_part(r.added.max(0), self.skill, ECO_ONE * ECO_WEEKS)
        };
        eco_part(full, self.size, 100)
    }
    /// Weekly dollars that owners expect to keep of a doubling of output per worker: profit
    /// doubles, but pay follows within a few years, so they count only a part of it.
    fn kept(&self) -> i64 {
        (self.profit + self.wages() * BEFORE_PAY / 1000).max(0)
    }
    /// Change something about a building and enter what that adds to the account of the country.
    pub(super) fn grow(
        &mut self,
        account: &mut EcoGrowth,
        tools: bool,
        change: impl FnOnce(&mut Self),
    ) {
        let before = self.potential();
        change(self);
        let more = self.potential() - before;
        if tools {
            account.methods += more;
        } else {
            account.capacity += more;
        }
    }
}
impl EcoLand {
    /// Millionths by which new plant in a province makes more per worker than what stands there. A
    /// country behind the leaders buys the machines that others use already, so whoever builds much
    /// catches up fast. This works less and less for plant that is good already.
    pub(super) fn fresher(&self, schooling: i64, skill: i64) -> i64 {
        let over = eco_part(skill, 1000, ECO_ONE * 3 / 2).clamp(1000, 5000);
        eco_part(self.copies(schooling) * FRESH, 1_000_000, over * over)
    }
    /// Imports in thousandths of GDP, as they would be in a country of middling size. A big country
    /// buys more from its own provinces, so the same share says that it is more open. In the figures
    /// for 2000 imports fall with the number of people to the power of 0.15 to 0.20.
    pub fn openness(&self) -> i64 {
        const MIDDLING: i64 = 2_700_000;
        let trade = eco_part(self.flows.imports, 1000, self.flows.gdp.max(1)).clamp(0, 1000);
        // Roots in millionths. An eighth and a sixteenth make the power of 0.19.
        let root = |v: i64| (v * 1_000_000).isqrt();
        let size = eco_part(self.at_work.max(1), 1_000_000, MIDDLING);
        let eighth = root(root(root(size)));
        trade * eighth * root(eighth) / 1_000_000_000_000
    }
    /// Thousandths of what the leaders know that a business can simply copy. It must lie behind
    /// them, see their goods and machines through trade, and have people who can read a manual and have
    /// not just learned something else.
    pub fn copies(&self, schooling: i64) -> i64 {
        // Schooling multiplies what comes in from abroad; the first schools matter most.
        let school = schooling.clamp(0, 1000);
        let grasp = 350 + 650 * school / (school + 100);
        let ways = (700 + self.openness().min(300)) * grasp / 1000;
        // New ways of working have to be learned: the more changed in the last three years, the less
        // can follow. Whoever came from a smallholding or from school has everything to learn, and
        // keeps those busy who could learn something new.
        let learned = self.growth.learned(self.hired);
        let room = (LEARNED_MOST - learned).clamp(0, LEARNED_MOST - LEARNED_EASILY);
        // Who makes next to nothing yet has neither the engineers nor the suppliers to copy with.
        let each = self.output_each().max(0);
        let footing = eco_part(each, 1000, each + FOOTING);
        self.behind() * ways / 1000 * footing / 1000 * room / (LEARNED_MOST - LEARNED_EASILY)
    }
    /// Thousandths of the cost of new capacity that the same gain in output per worker costs. Who
    /// is far behind copies what others have; who leads has to find out. Whoever makes far more
    /// than the best method promises pays dearly for every further step.
    pub fn tools_cost(&self, place: &EcoPlace, b: &EcoBuilding) -> i64 {
        let lead = 3000 - 2 * self.copies(place.schooling);
        let over = eco_part(b.skill, 1000, ECO_ONE * 3 / 2).clamp(1000, 5000);
        eco_part(lead, over * over, 1_000_000)
    }
    /// Millionths of better output that research has worked out and this building has not taken up.
    pub fn untried(&self, b: &EcoBuilding) -> i64 {
        (self.offers.get(&b.kind).copied().unwrap_or(0) - b.taken).max(0)
    }
    /// The gain in output per worker, in millionths, that `points` buy, and the points it takes.
    pub(super) fn tools_for(&self, place: &EcoPlace, b: &EcoBuilding, points: i64) -> (i64, i64) {
        const MOST: i64 = 60_000;
        let worth = eco_part(b.level_cost(self.cost), b.size, 100).max(1);
        let known = eco_part(worth, WORKED_OUT, 1000).max(1);
        let new = eco_part(worth, self.tools_cost(place, b), 1000).max(1);
        let ready = self.untried(b).min(MOST);
        let first = eco_part(points, 1_000_000, known).min(ready);
        let spent = eco_part(known, first, 1_000_000);
        let more = eco_part((points - spent).max(0), 1_000_000, new).min(MOST - first);
        let gain = (first + more).max(1);
        (gain, (spent + eco_part(new, more, 1_000_000)).max(1))
    }
    /// Yearly return on better tools, in ten-thousandths of their cost: the same people make more.
    pub(super) fn tools_yield(&self, place: &EcoPlace, b: &EcoBuilding) -> i64 {
        let worth = eco_part(b.level_cost(self.cost), b.size, 100).max(1);
        let cost = if self.untried(b) > 5_000 {
            WORKED_OUT
        } else {
            self.tools_cost(place, b)
        };
        eco_part(
            b.kept() * ECO_WEEKS,
            ECO_ONE,
            eco_part(worth, cost, 1000).max(1),
        )
    }
}
impl EcoLand {
    /// Habits of 2000 fade: each month homes move a two-hundred-and-fortieth of the way to what
    /// people of their wealth buy elsewhere.
    fn fade_habits(&mut self) {
        for v in self.habits.iter_mut().chain(&mut self.tastes) {
            *v += (1000 - *v) / 240;
        }
    }
}
impl EcoState {
    /// Once a month: private owners come to put back what lets their buildings grow with the
    /// number of people at work, and more where buildings earn more than they ask. What lenders
    /// abroad bring or take counts as well. It takes them years to change a habit.
    pub(super) fn put_back(&mut self) {
        let mut books: BTreeMap<String, (i64, i64)> = BTreeMap::new();
        for p in &self.places {
            let cost = self.lands[&p.land].cost;
            let sums = books.entry(p.land.clone()).or_default();
            for b in &p.buildings {
                if !b.info().public() && !b.is_informal() {
                    sums.0 += b.profit * ECO_WEEKS;
                    sums.1 += eco_part(b.level_cost(cost), b.size, 100);
                }
            }
        }
        for (code, l) in &mut self.lands {
            let (Some((profit, worth)), Some(year)) = (books.get(code), l.growth.years.last())
            else {
                continue;
            };
            let earns = eco_part(*profit, ECO_ONE, (*worth).max(1));
            let grow =
                i64::from(year.people.clamp(0, 400)) + (earns - ASKED).clamp(-1000, 3000) / 3;
            let wish = eco_part(*worth, grow, ECO_ONE) / ECO_WEEKS
                - eco_part(l.flows.gdp, l.lending, 1_000_000);
            let after = l.flows.dividends - l.flows.tax_dividends();
            let aim = eco_part(wish, ECO_ONE, after.max(1)).clamp(200, 8500);
            let aim = (aim * (100 - HABIT) + l.reinvest * HABIT) / 100;
            let now = l.put_back.unwrap_or(l.reinvest);
            l.put_back = Some(now + (aim - now) / 60);
        }
    }
    /// Once a month: savings move towards the countries where businesses that sell to the whole
    /// market earn more. Poor countries must offer more, because lenders trust them less. Nobody
    /// lends for long what is missing at home.
    pub(super) fn follow_returns(&mut self) {
        let mut books: BTreeMap<String, (i64, i64)> = BTreeMap::new();
        for p in &self.places {
            let cost = self.lands[&p.land].cost;
            let sums = books.entry(p.land.clone()).or_default();
            for b in &p.buildings {
                if b.info().needs_roads() && !b.info().public() && !b.is_informal() {
                    sums.0 += b.profit * ECO_WEEKS;
                    sums.1 += eco_part(b.level_cost(cost), b.size, 100);
                }
            }
        }
        let (profit, worth) = books.values().fold((0, 0), |a, b| (a.0 + b.0, a.1 + b.1));
        let world = eco_part(profit, ECO_ONE, worth.max(1));
        for (code, l) in &mut self.lands {
            let Some((profit, worth)) = books.get(code) else {
                continue;
            };
            let home = eco_part(*profit, ECO_ONE, (*worth).max(1));
            let better = home - world - l.behind() * DISTRUST / 1000;
            // Who has too little left at home to lend as before lends less, whatever others earn.
            // Otherwise a slump would drive out the savings that could end it.
            let most = -eco_part(l.pool.max(0), 1_000_000, (l.flows.gdp * LENT_WEEKS).max(1));
            if l.lending < most {
                l.lending += (most - l.lending) / 12;
                continue;
            }
            l.lending = (l.lending + better.clamp(-500, 500)).clamp(-300_000, 60_000);
        }
    }
    /// A government left to itself does not hoard. While it has its reserve, the surplus of the week
    /// goes to investors at home and abroad, as the savings of oil states do; what it has beyond half
    /// as much again as its reserve follows over half a year.
    pub(super) fn lend_reserves(&mut self) {
        for l in self.lands.values_mut().filter(|l| l.auto_taxes) {
            let aim = l.flows.outlays * ECO_TREASURY_WEEKS;
            let surplus = l.flows.revenue() - l.flows.outlays;
            let lent = surplus.clamp(0, (l.treasury - aim).max(0))
                + (l.treasury - aim * 3 / 2).max(0) / 26;
            l.treasury -= lent;
            l.pool += lent;
        }
    }
    pub(super) fn fade_habits(&mut self) {
        self.lands.values_mut().for_each(EcoLand::fade_habits);
    }
    /// Every quarter a part of all machines is worn out and replaced, which owners pay for as wear.
    /// The new one is of today's kind: it has what research worked out since, and in a country
    /// behind the leaders a part of what others use already.
    pub(super) fn replace_worn(&mut self) {
        if !self.week.is_multiple_of(QUARTER) {
            return;
        }
        for p in &mut self.places {
            let land = self.lands.get_mut(&p.land).expect("a country");
            let newer = land.copies(p.schooling) * NEWER;
            for b in &mut p.buildings {
                if b.info().public() || b.is_informal() || b.posts() == 0 {
                    continue;
                }
                let years = ECO_WEEKS * b.info().life * b.posts();
                let part = |v: i64| eco_part(v, i64::from(QUARTER) * b.staff.min(b.posts()), years);
                let over = eco_part(b.skill, 1000, ECO_ONE * 3 / 2).clamp(1000, 5000);
                let known = part(land.untried(b));
                let gain = known + eco_part(part(newer), 1_000_000, over * over);
                b.taken += known;
                b.grow(&mut land.growth, true, |b| {
                    b.skill += eco_part(b.skill, gain, 1_000_000);
                });
            }
        }
    }
    /// Once a year the account of growth is closed and the next one opened.
    pub(super) fn close_accounts(&mut self) {
        if self.week % ECO_YEAR != 12 {
            return;
        }
        for l in self.lands.values_mut() {
            let (real, workers) = (l.flows.real, l.at_work);
            l.growth.close(real, workers, l.hired);
        }
    }
    /// Dollars that another method costs at today's price of building.
    pub fn refit_cost(&self, place: &EcoPlace, b: &EcoBuilding) -> i64 {
        let points = self.refit(place, b, b.method, true).points;
        eco_part(points, self.price_in(place, ECO_POINTS), ECO_ONE)
    }
    /// The site that gives a building another method.
    pub(super) fn refit(
        &self,
        place: &EcoPlace,
        b: &EcoBuilding,
        method: [u8; 3],
        ordered: bool,
    ) -> EcoProject {
        let worth = eco_part(b.level_cost(self.lands[&place.land].cost), b.size, 100);
        EcoProject {
            id: 0,
            place: place.id.clone(),
            kind: b.kind,
            size: 1,
            renews: true,
            method: Some(method),
            points: eco_part(worth, REFIT, 1000).max(1),
            done: 0,
            pace: 0,
            private: !ordered,
            ordered,
        }
    }
    pub(super) fn queue_refits(&mut self, refits: Vec<EcoProject>) {
        for mut q in refits {
            self.next_project += 1;
            q.id = self.next_project;
            let code = self.place(&q.place).expect("a place").land.clone();
            self.lands.get_mut(&code).expect("a country").queue.push(q);
        }
    }
    /// Whether a building waits for another method already.
    pub(super) fn refits(&self, place: &EcoPlace, kind: u8) -> bool {
        let queue = &self.lands[&place.land].queue;
        queue
            .iter()
            .any(|q| q.method.is_some() && q.kind == kind && q.place == place.id)
    }
}
