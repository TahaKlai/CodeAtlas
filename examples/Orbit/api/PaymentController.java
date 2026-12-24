package orbit.api;

import orbit.service.PaymentService;
import org.springframework.web.bind.annotation.RestController;

@RestController
public class PaymentController {
    private final PaymentService paymentService;

    public PaymentController(PaymentService paymentService) {
        this.paymentService = paymentService;
    }

    public boolean exists(long id) {
        return paymentService.exists(id);
    }
}
