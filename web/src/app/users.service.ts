import { HttpClient } from "@angular/common/http";
import { Injectable, inject } from "@angular/core";
import { Observable } from "rxjs";
import { User, UsersResponse } from "./api.models";

@Injectable({ providedIn: "root" })
export class UsersService {
  private readonly http = inject(HttpClient);
  private readonly baseUrl = "/api/users";

  search(): Observable<UsersResponse> {
    return this.http.get<UsersResponse>(this.baseUrl);
  }

  create(username: string, lastIp: string): Observable<User> {
    return this.http.post<User>(this.baseUrl, {
      username,
      last_ip: lastIp,
    });
  }
}
