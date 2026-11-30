package leetcode

type Cashier struct {
	productToPrice map[int]int
	customers      int
	n              int
	discount       float64
}

func CashierConstructor(n int, discount int, products []int, prices []int) Cashier {
	productToPrice := make(map[int]int, len(products))
	for i, p := range products {
		productToPrice[p] = prices[i]
	}

	return Cashier{
		productToPrice: productToPrice,
		n:              n,
		discount:       1 - float64(discount)/100,
	}
}

func (this *Cashier) GetBill(product []int, amount []int) (bill float64) {
	for i, p := range product {
		bill += float64(this.productToPrice[p] * amount[i])
	}
	this.customers++
	if this.customers%this.n == 0 {
		bill *= this.discount
	}

	return
}

/**
 * Your Cashier object will be instantiated and called as such:
 * obj := Constructor(n, discount, products, prices);
 * param_1 := obj.GetBill(product,amount);
 */
