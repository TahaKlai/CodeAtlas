import { Component } from '@angular/core';
import { TrackingService } from './tracking.service';

@Component({ selector: 'app-tracking', template: '<h2>Parcel tracking</h2>' })
export class TrackingComponent {
  constructor(private tracking: TrackingService) {}

  refresh(id: number) {
    return this.tracking.lookup(id);
  }
}
