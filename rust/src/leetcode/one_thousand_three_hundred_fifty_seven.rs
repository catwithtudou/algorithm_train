pub struct Solution;

use std::collections::HashMap;

struct Cashier {
    product_to_price: HashMap<i32, i32>,
    customers: i32,
    n: i32,
    discount: f64,
}

impl Cashier {
    fn new(n: i32, discount: i32, products: Vec<i32>, prices: Vec<i32>) -> Self {
        let product_to_price = products.into_iter().zip(prices).collect();

        Self {
            product_to_price,
            customers: 0,
            n,
            discount: 1.0 - f64::from(discount) / 100.0,
        }
    }

    fn get_bill(&mut self, product: Vec<i32>, amount: Vec<i32>) -> f64 {
        let mut bill: f64 = product
            .into_iter()
            .zip(amount)
            .map(|(p, a)| f64::from(self.product_to_price[&p] * a))
            .sum();

        self.customers += 1;
        if self.customers % self.n == 0 {
            bill *= self.discount;
        }

        bill
    }
}