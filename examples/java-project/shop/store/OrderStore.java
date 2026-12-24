package shop.store;

import shop.core.Order;

public interface OrderStore {
    void save(Order order);
}
