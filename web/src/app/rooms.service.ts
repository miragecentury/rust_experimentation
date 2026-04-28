import { HttpClient } from "@angular/common/http";
import { Injectable, inject } from "@angular/core";
import { Observable } from "rxjs";
import { Room, RoomMembership, RoomsResponse } from "./api.models";

@Injectable({ providedIn: "root" })
export class RoomsService {
  private readonly http = inject(HttpClient);
  private readonly baseUrl = "/api/rooms";

  search(): Observable<RoomsResponse> {
    return this.http.get<RoomsResponse>(this.baseUrl);
  }

  create(title: string, description: string): Observable<Room> {
    return this.http.post<Room>(this.baseUrl, { title, description });
  }

  join(roomId: string, userId: string): Observable<RoomMembership> {
    return this.http.post<RoomMembership>(
      `${this.baseUrl}/${roomId}/users/${userId}/join`,
      {}
    );
  }
}
