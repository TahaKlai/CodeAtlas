package orbit.store;

import orbit.domain.Payment;
import org.springframework.stereotype.Repository;

@Repository
public interface PaymentRepository {
    Payment findById(long id);
    void save(Payment value);
}
