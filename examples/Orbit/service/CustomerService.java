package orbit.service;

import orbit.store.CustomerRepository;
import org.springframework.stereotype.Service;

@Service
public class CustomerService {
    private final CustomerRepository customerRepository;

    public CustomerService(CustomerRepository customerRepository) {
        this.customerRepository = customerRepository;
    }

    public boolean exists(long id) {
        return customerRepository.findById(id) != null;
    }
}
