import { Injectable } from '@angular/core';
import { HttpClient } from '@angular/common/http';

@Injectable({ providedIn: 'root' })
export class TrackingService {
  constructor(private http: HttpClient) {}

  lookup(id: number) {
    return this.http.get(`/api/parcels/${id}`);
  }

  follow(link: string) {
    return this.http.get(link);
  }
}
