package orbit.api;

import orbit.service.OrderService;
import org.springframework.web.bind.annotation.RestController;

@RestController
public class OrderController {
    private final OrderService orderService;

    public OrderController(OrderService orderService) {
        this.orderService = orderService;
    }

    public boolean exists(long id) {
        return orderService.exists(id);
    }
}
