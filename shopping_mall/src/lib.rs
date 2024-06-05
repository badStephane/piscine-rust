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
    if employees.is_empty(){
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
    
}
pub fn check_for_securities(m: &mut Mall, mut guards: Vec<Guard>) {
    
}
pub fn cut_or_raise(m: &mut Mall) {
    
}