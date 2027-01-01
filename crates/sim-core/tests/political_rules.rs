//! Orders of the political half that could be repeated for free, outlived their reason or
//! promised what they did not do. Every case runs over several kinds of countries.
use sim_core::*;

fn id(code: &str) -> CountryId {
    CountryId(code.into())
}
fn campaign(player: &str) -> (Content, World) {
    let content = Content::grand_strategy_bundled().unwrap();
    let world = World::new(&content, id(player), 7).unwrap();
    (content, world)
}
fn st(world: &World) -> &StrategyState {
    world.strategy.as_ref().unwrap()
}
fn st_mut(world: &mut World) -> &mut StrategyState {
    world.strategy.as_mut().unwrap()
}
fn days(world: &mut World, content: &Content, n: u32) {
    world.advance(content, DaySpan::new(n)).unwrap();
    world.validate(content).unwrap();
}
fn quote(world: &World, content: &Content, action: &StrategyAction) -> Result<Quote, String> {
    world.strategy_quote(content, &world.player, action)
}
fn issue(world: &mut World, content: &Content, action: StrategyAction) -> Result<(), String> {
    let me = world.player.clone();
    st_mut(world).nations.get_mut(&me).unwrap().influence = INFLUENCE_CAP;
    world.issue(content, Action::Strategy { action })
}
fn ok(world: &mut World, content: &Content, action: StrategyAction) {
    let told = format!("{} {action:?}", world.player.0);
    issue(world, content, action).unwrap_or_else(|e| panic!("{told}: {e}"));
}
fn statecraft(order: OrgOrder) -> StrategyAction {
    StrategyAction::Statecraft(StatecraftOrder::Organisation(order))
}

// ---- Organisations ------------------------------------------------------------

#[test]
fn a_suspended_member_cannot_walk_back_into_a_full_seat() {
    let (_, first) = campaign("GBR");
    let suspended: Vec<(u64, String)> = st(&first)
        .statecraft
        .orgs
        .list
        .iter()
        .flat_map(|o| o.members.iter().map(move |m| (o.id, m)))
        .filter(|(_, m)| matches!(m.standing, OrgStanding::Suspended { .. }))
        .filter(|(_, m)| first.countries.contains_key(&id(&m.code)))
        .map(|(o, m)| (o, m.code.clone()))
        .collect();
    assert!(suspended.len() >= 2, "{suspended:?}");
    let mut tried = 0;
    for (org, code) in suspended {
        let (content, mut world) = campaign(&code);
        let seat = |w: &World| {
            let o = st(w).statecraft.orgs.get(org).unwrap();
            o.member(&code).unwrap().clone()
        };
        let before = seat(&world).standing;
        let route = world.org_routes(&content, &id(&code))[0];
        ok(
            &mut world,
            &content,
            statecraft(OrgOrder::Leave { org, route }),
        );
        if !matches!(seat(&world).standing, OrgStanding::Leaving { .. }) {
            continue; // The country votes on it first.
        }
        tried += 1;
        assert!(
            !seat(&world).active(),
            "{code} gains no benefits by leaving"
        );
        let bytes = persistence::encode(&world, &content).unwrap();
        let mut world = persistence::decode(&bytes, &content).unwrap();
        let stay = statecraft(OrgOrder::Stay { org });
        let q = quote(&world, &content, &stay).unwrap();
        assert!(q.lines.iter().any(|l| l.contains("suspended")), "{q:?}");
        ok(&mut world, &content, stay);
        assert_eq!(seat(&world).standing, before, "{code}");
        world.validate(&content).unwrap();
    }
    assert!(tried >= 2);
}

#[test]
fn a_full_member_on_notice_is_stored_as_before_and_can_stay_in_full() {
    for (code, key) in [("BRA", "oas"), ("IND", "commonwealth")] {
        let (content, mut world) = campaign(code);
        let orgs = &st(&world).statecraft.orgs.list;
        let org = orgs.iter().find(|o| o.key == key).unwrap().id;
        let route = world.org_routes(&content, &id(code))[0];
        ok(
            &mut world,
            &content,
            statecraft(OrgOrder::Leave { org, route }),
        );
        let seat = |w: &World| {
            let o = st(w).statecraft.orgs.get(org).unwrap();
            o.member(code).unwrap().clone()
        };
        let notice = seat(&world);
        assert!(notice.active() && !notice.full(), "{code}");
        // The form that saves had before a notice could remember a suspension.
        let stored = serde_json::to_value(&notice.standing).unwrap();
        let fields: Vec<&String> = stored["leaving"].as_object().unwrap().keys().collect();
        assert_eq!(fields, ["talks", "until"]);
        let read: OrgStanding = serde_json::from_value(stored).unwrap();
        assert_eq!(read, notice.standing);
        ok(&mut world, &content, statecraft(OrgOrder::Stay { org }));
        assert!(seat(&world).full(), "{code}");
    }
}
