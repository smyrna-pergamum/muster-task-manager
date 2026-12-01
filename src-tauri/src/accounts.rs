//! Users view: local accounts from sysinfo plus per-user resource totals
//! ("sessions") aggregated from the latest process snapshot.

use crate::model::{Account, Proc, Session};
use std::collections::{BTreeMap, HashSet};
use sysinfo::Users;

/// Sum CPU, memory and disk I/O per user, busiest first.
pub fn sessions(procs: &[Proc]) -> Vec<Session> {
    let mut map: BTreeMap<String, Session> = BTreeMap::new();
    for p in procs {
        let user = p.user.clone().unwrap_or_else(|| "(system)".into());
        let s = map.entry(user.clone()).or_insert_with(|| Session { user, ..Default::default() });
        s.processes += 1;
        s.cpu += p.cpu;
        s.mem += p.mem;
        s.read_bps += p.read_bps;
        s.write_bps += p.write_bps;
    }
    let mut v: Vec<Session> = map.into_values().collect();
    v.sort_by(|a, b| b.mem.cmp(&a.mem).then(a.user.cmp(&b.user)));
    v
}

pub fn accounts(procs: &[Proc]) -> Vec<Account> {
    let active: HashSet<&str> = procs.iter().filter_map(|p| p.user.as_deref()).collect();
    let users = Users::new_with_refreshed_list();
    let mut v: Vec<Account> = users
        .iter()
        .map(|u| Account {
            name: u.name().to_string(),
            id: u.id().to_string(),
            groups: {
                let mut g: Vec<String> = u.groups().iter().map(|g| g.name().to_string()).collect();
                g.sort();
                g
            },
            active: active.contains(u.name()),
        })
        .collect();
    v.sort_by(|a, b| b.active.cmp(&a.active).then(a.name.to_lowercase().cmp(&b.name.to_lowercase())));
    v
}

#[cfg(test)]
mod tests {
    use super::*;

    fn p(user: Option<&str>, cpu: f32, mem: u64) -> Proc {
        Proc { user: user.map(String::from), cpu, mem, ..Default::default() }
    }

    #[test]
    fn sessions_aggregate_per_user() {
        let v = sessions(&[p(Some("ana"), 5.0, 100), p(Some("ana"), 2.5, 50), p(None, 1.0, 400), p(Some("bob"), 0.0, 10)]);
        assert_eq!(v.len(), 3);
        assert_eq!(v[0].user, "(system)");
        let ana = v.iter().find(|s| s.user == "ana").unwrap();
        assert_eq!((ana.processes, ana.mem), (2, 150));
        assert!((ana.cpu - 7.5).abs() < 1e-6);
    }

    #[test]
    fn accounts_list_is_sorted() {
        let v = accounts(&[]);
        assert!(v.windows(2).all(|w| w[0].name.to_lowercase() <= w[1].name.to_lowercase()));
    }
}
