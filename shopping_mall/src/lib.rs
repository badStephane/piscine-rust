pub mod mall;
use std::cmp::Ordering;
use crate::mall::floor::store::employee::Employee;
use crate::mall::floor::store::Store;
use crate::mall::guard::Guard;
use crate::mall::Mall;
pub use crate::mall::floor::store;
pub use crate::mall::floor;
pub fn biggest_store(m: Mall) -> Store {
    m.floors.into_iter()
        .flat_map(|floor| floor.stores.into_iter())
        .max_by_key(|store| store.square_meters).unwrap()
}
pub fn highest_paid_employee(m: Mall) -> Vec<Employee> {
    let mut employees: Vec<_> = m.floors.into_iter()
        .flat_map(|floor| floor.stores.into_iter())
        .flat_map(|store| store.employees.into_iter())
        .collect();
    employees.sort_by(|a, b| b.salary.partial_cmp(&a.salary).unwrap_or(Ordering::Equal));
    if employees.is_empty() {
        return employees;
    }
    let max = employees[0].salary;
    employees.into_iter().take_while(|e| e.salary == max).collect()
}
pub fn nbr_of_employees(m: Mall) -> usize {
    let employees = m.floors.iter()
        .flat_map(|floor| floor.stores.iter())
        .flat_map(|store| store.employees.iter())
        .count();
    let guards = m.guards.len();
    employees + guards
}
pub fn fire_old_securities(m: &mut Mall) {
    let old_bois: Vec<_> = m.guards.iter()
        .filter(|&guard| guard.age >= 50)
        .map(|guard| guard.name.clone())
        .collect();
    for name in old_bois {
        m.fire_guard(name)
    }
}
pub fn check_for_securities(m: &mut Mall, mut guards: Vec<Guard>) {
    let total_space = m.floors.iter()
        .fold(0, |v, floor| v + floor.size_limit);
    let mut guarded_space = 200 * m.guards.len() as u64;
    while guarded_space < total_space && !guards.is_empty() {
        m.hire_guard(guards.pop().unwrap());
        guarded_space += 200;
    }
}
pub fn cut_or_raise(m: &mut Mall) {
    let employees = m.floors.iter_mut()
        .flat_map(|floor| floor.stores.iter_mut())
        .flat_map(|store| store.employees.iter_mut());
    for employ in employees {
        let amount = employ.salary * 0.1;
        if employ.working_hours.1 - employ.working_hours.0 > 10 {
            employ.raise(amount)
        } else {
            employ.cut(amount)
        };
    }
}