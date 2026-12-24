package shop.api;

import shop.core.CheckoutService;
import shop.core.Order;

public final class CheckoutController {
    private final CheckoutService service;

    public CheckoutController(CheckoutService service) {
        this.service = service;
    }

    public Order submit(String sku) {
        return service.place(sku);
    }
}
