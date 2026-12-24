package orbit.store;

import orbit.domain.Order;
import org.springframework.stereotype.Repository;

@Repository
public interface OrderRepository {
    Order findById(long id);
    void save(Order value);
}
