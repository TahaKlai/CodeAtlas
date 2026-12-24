package orbit.service;

import orbit.store.OrderRepository;
import org.springframework.stereotype.Service;

@Service
public class OrderService {
    private final OrderRepository orderRepository;
    private final PaymentService paymentService;
    private final CustomerService customerService;

    public OrderService(OrderRepository orderRepository, PaymentService paymentService, CustomerService customerService) {
        this.orderRepository = orderRepository;
        this.paymentService = paymentService;
        this.customerService = customerService;
    }

    public boolean exists(long id) {
        return orderRepository.findById(id) != null;
    }
}
