use shopping_mall::*;

fn biggest_store(mall: Mall) -> store::Store {
    let mut biggest: Option<store::Store> = None;

    for floor in mall.floors {
        for store in floor.stores {
            if let Some(ref big_store) = biggest {
                if store.square_meters > big_store.square_meters {
                    biggest = Some(store);
                }
            } else {
                biggest = Some(store);
            }
        }
    }

    biggest.expect("Mall has no stores")
}

fn highest_paid_employee(mall: Mall) -> Vec<floor::store::employee::Employee> {
    let mut highest_paid: Vec<floor::store::employee::Employee> = Vec::new();
    let mut max_salary = 0.0;

    for floor in mall.floors {
        for store in floor.stores {
            for employee in store.employees {
                if employee.salary > max_salary {
                    highest_paid.clear();
                    highest_paid.push(employee.clone());
                    max_salary = employee.salary;
                } else if (employee.salary - max_salary).abs() < f64::EPSILON {
                    highest_paid.push(employee.clone());
                }
            }
        }
    }

    highest_paid
}

fn nbr_of_employees(mall: Mall) -> usize {
    let mut count = 0;

    for floor in mall.floors {
        for store in floor.stores {
            count += store.employees.len();
        }
    }

    count + mall.guards.len()
}

fn check_for_securities(mall: &mut Mall, new_guards: Vec<guard::Guard>) {
    let total_square_meters: u64 = mall.floors.iter().map(|floor| {
        floor.stores.iter().map(|store| store.square_meters).sum::<u64>()
    }).sum();

    let required_guards = (total_square_meters / 200) as usize;
    let current_guards = mall.guards.len();

    if required_guards > current_guards {
        for _ in 0..(required_guards - current_guards) {
            if let Some(guard) = new_guards.iter().next() {
                mall.hire_guard(guard.clone());
            }
        }
    }
}

fn cut_or_raise(mall: &mut Mall) {
    for floor in &mut mall.floors {
        for store in &mut floor.stores {
            for employee in &mut store.employees {
                let working_hours = employee.working_hours.1 - employee.working_hours.0;
                if working_hours > 10 {
                    employee.salary *= 1.10;
                } else {
                    employee.salary *= 0.90;
                }
            }
        }
    }
}
