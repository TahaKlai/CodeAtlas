package orbit.store;

import orbit.domain.Customer;
import org.springframework.stereotype.Repository;

@Repository
public interface CustomerRepository {
    Customer findById(long id);
    void save(Customer value);
}
