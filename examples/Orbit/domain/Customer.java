package orbit.domain;

import jakarta.persistence.Entity;

@Entity
public class Customer {
    private long id;
    public long getId() { return id; }
}
