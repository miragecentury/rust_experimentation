import { CommonModule } from "@angular/common";
import { Component, inject } from "@angular/core";
import { FormsModule } from "@angular/forms";
import { firstValueFrom } from "rxjs";
import { Room, User, WsServerEvent } from "./api.models";
import { RoomsService } from "./rooms.service";
import { UsersService } from "./users.service";
import { WsChatService } from "./ws-chat.service";

@Component({
  selector: "app-root",
  imports: [CommonModule, FormsModule],
  templateUrl: "./app.component.html",
  styleUrl: "./app.component.css",
})
export class AppComponent {
  private readonly usersService = inject(UsersService);
  private readonly roomsService = inject(RoomsService);
  private readonly wsChatService = inject(WsChatService);

  users: User[] = [];
  rooms: Room[] = [];
  wsEvents: string[] = [];
  chatMessages: string[] = [];
  lastError = "";

  newUsername = "alice";
  newUserIp = "127.0.0.1";
  newRoomTitle = "General";
  newRoomDescription = "Main room";
  selectedUserId = "";
  selectedRoomId = "";
  chatInput = "hello from angular";

  wsConnected = false;

  async ngOnInit(): Promise<void> {
    await this.refreshAll();
  }

  async refreshAll(): Promise<void> {
    await Promise.all([this.refreshUsers(), this.refreshRooms()]);
  }

  async refreshUsers(): Promise<void> {
    try {
      const response = await firstValueFrom(this.usersService.search());
      this.users = response.users;
      if (!this.selectedUserId && this.users.length > 0) {
        this.selectedUserId = this.users[0].id;
      }
    } catch (error) {
      this.setError(error, "Failed to fetch users");
    }
  }

  async refreshRooms(): Promise<void> {
    try {
      const response = await firstValueFrom(this.roomsService.search());
      this.rooms = response.rooms;
      if (!this.selectedRoomId && this.rooms.length > 0) {
        this.selectedRoomId = this.rooms[0].id;
      }
    } catch (error) {
      this.setError(error, "Failed to fetch rooms");
    }
  }

  async createUser(): Promise<void> {
    try {
      const created = await firstValueFrom(
        this.usersService.create(this.newUsername, this.newUserIp)
      );
      this.users = [created, ...this.users];
      this.selectedUserId = created.id;
      this.lastError = "";
    } catch (error) {
      this.setError(error, "Failed to create user");
    }
  }

  async createRoom(): Promise<void> {
    try {
      const created = await firstValueFrom(
        this.roomsService.create(this.newRoomTitle, this.newRoomDescription)
      );
      this.rooms = [created, ...this.rooms];
      this.selectedRoomId = created.id;
      this.lastError = "";
    } catch (error) {
      this.setError(error, "Failed to create room");
    }
  }

  async joinRoomViaRest(): Promise<void> {
    if (!this.selectedRoomId || !this.selectedUserId) {
      this.lastError = "Select both user and room before joining.";
      return;
    }
    try {
      const membership = await firstValueFrom(
        this.roomsService.join(this.selectedRoomId, this.selectedUserId)
      );
      this.lastError = "";
      this.wsEvents.unshift(
        `joined via REST: room=${membership.room_id} user=${membership.user_id}`
      );
    } catch (error) {
      this.setError(error, "Failed to join room");
    }
  }

  connectWs(): void {
    this.wsChatService.connect((event) => {
      if (typeof event === "string") {
        this.wsConnected = event === "connected";
        if (event === "socket_error") {
          this.lastError =
            "WebSocket connect failed. Create a user first so the browser has the auth cookie.";
        }
        this.wsEvents.unshift(event);
        return;
      }

      this.handleWsEvent(event);
    });
    this.lastError = "";
  }

  disconnectWs(): void {
    this.wsChatService.disconnect();
    this.wsConnected = false;
  }

  subscribeRoom(): void {
    if (!this.selectedRoomId) {
      this.lastError = "Select a room before subscribing.";
      return;
    }
    this.sendWsCommand({ type: "subscribe", room_id: this.selectedRoomId });
  }

  sendMessage(): void {
    if (!this.selectedRoomId) {
      this.lastError = "Select a room before sending messages.";
      return;
    }
    this.sendWsCommand({
      type: "send_message",
      room_id: this.selectedRoomId,
      message: this.chatInput,
    });
  }

  private sendWsCommand(command: Record<string, unknown>): void {
    const sent = this.wsChatService.send(command);
    if (!sent) {
      this.lastError = "WebSocket is not connected.";
      return;
    }
    this.lastError = "";
  }

  private handleWsEvent(event: WsServerEvent): void {
    if (event.type === "room_event" && event.payload) {
      this.chatMessages.unshift(JSON.stringify(event.payload));
      return;
    }
    if (event.type === "error" && event.message) {
      this.lastError = event.message;
    }
    this.wsEvents.unshift(JSON.stringify(event));
  }

  private setError(error: unknown, prefix: string): void {
    this.lastError = `${prefix}: ${this.stringifyError(error)}`;
  }

  private stringifyError(error: unknown): string {
    if (error instanceof Error) {
      return error.message;
    }
    return String(error);
  }
}
