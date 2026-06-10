export interface HsmsConfig {
  host: string;
  port: number;
  deviceId: number;
  t3TimeoutMs: number;
  t5TimeoutMs: number;
  t6TimeoutMs: number;
  t7TimeoutMs: number;
  t8TimeoutMs: number;
  linktestIntervalMs: number;
}

export interface ConnectionStatus {
  state: string;
  session_id: number;
  peer_ip: string;
  peer_port: number;
  connected_since: string | null;
  last_linktest: string | null;
  messages_sent: number;
  messages_received: number;
}

export interface Secs2Node {
  format: string;
  format_code: number;
  value: string | null;
  children: Secs2Node[] | null;
  raw_hex: string;
  byte_length: number;
}

export interface HsmsMessage {
  stream: number;
  function: number;
  p_type: number;
  s_type: number;
  direction: string;
  system_bytes: string;
  timestamp: string;
  payload_hex: string;
  decoded: Secs2Node | null;
}

declare global {
  interface Window {
    secsGem: {
      connect: (config: HsmsConfig) => Promise<{ data?: ConnectionStatus; error?: string }>;
      disconnect: () => Promise<{ data?: boolean; error?: string }>;
      getStatus: () => Promise<{ data?: ConnectionStatus; error?: string }>;
      sendMessage: (stream: number, functionCode: number, payload: number[]) => Promise<{ data?: HsmsMessage; error?: string }>;
      sendSelect: () => Promise<{ data?: HsmsMessage; error?: string }>;
      sendLinktest: () => Promise<{ data?: HsmsMessage; error?: string }>;
      sendS1F1: () => Promise<{ data?: HsmsMessage; error?: string }>;
      sendS1F13: () => Promise<{ data?: HsmsMessage; error?: string }>;
      sendS1F17: () => Promise<{ data?: HsmsMessage; error?: string }>;
      decodeSecs2: (data: number[]) => Promise<{ data?: Secs2Node; error?: string }>;
      encodeSecs2: (node: Secs2Node) => Promise<{ data?: number[]; error?: string }>;
      onConnectionChange: (callback: (status: ConnectionStatus) => void) => void;
      onMessage: (callback: (message: HsmsMessage) => void) => void;
      onError: (callback: (error: string) => void) => void;
      removeListeners: (channel: string) => void;
    };
  }
}
