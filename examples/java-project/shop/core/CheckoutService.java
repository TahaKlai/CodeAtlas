package shop.core;

import shop.store.OrderStore;

public final class CheckoutService extends ShopComponent implements Checkout {
    private final OrderStore store;

    public CheckoutService(OrderStore store) {
        this.store = store;
    }

    @Override
    public Order place(String sku) {
        Order order = new Order(sku);
        store.save(order);
        return order;
    }
}

abstract class ShopComponent {}
interface Checkout {
    Order place(String sku);
}
