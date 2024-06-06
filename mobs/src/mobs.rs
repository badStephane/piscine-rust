pub mod boss;
pub mod member;

use boss::Boss;
use member::{Member, Role};

#[derive(Debug, Clone, PartialEq)]
pub struct Mob {
    pub name: String,
    pub boss: Boss,
    pub members: Vec<Member>,
    pub cities: Vec<(String, u8)>,
    pub wealth: u32,
}

impl Mob {
    pub fn recruit(&mut self, name: &str, age: u8) {
        let member = Member::new(name, Role::Associate, age);
        self.members.push(member);
    }

    pub fn attack(&mut self, other: &mut Mob) {
        let self_power: u32 = self.members.iter().map(|m| &m.role as &Role).map(|r| *r as u32).sum();
        let other_power: u32 = other.members.iter().map(|m| &m.role as &Role).map(|r| *r as u32).sum();

        if self_power == 0 || other_power == 0 {
            return;
        }

        if self_power < other_power || (self_power == other_power && self.members.len() <= other.members.len()) {
            self.members.pop();
        } else {
            other.members.pop();
        }

        if other.members.is_empty() {
            self.cities.extend(other.cities.drain(..));
            self.wealth += other.wealth;
            other.wealth = 0;
        }
    }

    pub fn steal(&mut self, other: &mut Mob, amount: u32) {
        let steal_amount = amount.min(other.wealth);
        other.wealth -= steal_amount;
        self.wealth += steal_amount;
    }

    pub fn conquer_city(&mut self, other_mobs: &[Mob], city_name: &str, city_value: u8) {
        for mob in other_mobs {
            if mob.cities.iter().any(|(name, _)| name == city_name) {
                return;
            }
        }
        self.cities.push((city_name.to_string(), city_value));
    }
}
