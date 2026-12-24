package orbit.domain;

import jakarta.persistence.Entity;

@Entity
public class Order {
    private long id;
    public long getId() { return id; }
}
