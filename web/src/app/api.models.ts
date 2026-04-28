export interface User {
  id: string;
  username: string;
  last_ip: string;
  created_at: string;
  updated_at: string;
  deleted_at: string | null;
}

export interface UsersResponse {
  users: User[];
  total: number;
  page: number;
  page_size: number;
}

export interface Room {
  id: string;
  title: string;
  description: string;
  created_at: string;
  updated_at: string;
  deleted_at: string | null;
}

export interface RoomsResponse {
  rooms: Room[];
  total: number;
  page: number;
  page_size: number;
}

export interface RoomMembership {
  id: string;
  room_id: string;
  user_id: string;
  created_at: string;
}

export interface WsServerEvent {
  type: "ack" | "error" | "room_event" | "presence_update";
  action?: string;
  message?: string;
  payload?: unknown;
  room_id?: string;
  user_id?: string;
}
