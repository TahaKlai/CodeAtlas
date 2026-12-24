package shop.core;

public final class Order {
    public enum Status { PENDING, PAID }
    public final String sku;

    public Order(String sku) {
        this.sku = sku;
    }
}
