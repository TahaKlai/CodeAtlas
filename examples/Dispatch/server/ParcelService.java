package dispatch;

import org.springframework.stereotype.Service;

@Service
public class ParcelService {
    private final ParcelRepository parcels;

    public ParcelService(ParcelRepository parcels) {
        this.parcels = parcels;
    }

    public String status(long id) {
        return parcels.status(id);
    }
}

interface ParcelRepository {
    String status(long id);
}
