package dispatch;

import org.springframework.web.bind.annotation.*;

@RestController
@RequestMapping("/api/parcels")
public class ParcelController {
    private final ParcelService service;

    public ParcelController(ParcelService service) {
        this.service = service;
    }

    @GetMapping("/{id}")
    public String status(@PathVariable long id) {
        return service.status(id);
    }
}
