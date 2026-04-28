import { Injectable } from "@angular/core";
import { WsServerEvent } from "./api.models";

@Injectable({ providedIn: "root" })
export class WsChatService {
  private socket: WebSocket | null = null;

  connect(onEvent: (event: WsServerEvent | string) => void): void {
    this.disconnect();

    const wsProtocol = window.location.protocol === "https:" ? "wss:" : "ws:";
    const wsUrl = `${wsProtocol}//${window.location.host}/api/ws`;
    this.socket = new WebSocket(wsUrl);

    this.socket.onopen = () => onEvent("connected");
    this.socket.onclose = (event) => onEvent(`disconnected:${event.code}`);
    this.socket.onerror = () => onEvent("socket_error");
    this.socket.onmessage = (message) => {
      try {
        onEvent(JSON.parse(message.data) as WsServerEvent);
      } catch (_error) {
        onEvent(`non_json_event:${String(message.data)}`);
      }
    };
  }

  disconnect(): void {
    if (this.socket) {
      this.socket.close();
      this.socket = null;
    }
  }

  send(command: Record<string, unknown>): boolean {
    if (!this.socket || this.socket.readyState !== WebSocket.OPEN) {
      return false;
    }
    this.socket.send(JSON.stringify(command));
    return true;
  }
}
