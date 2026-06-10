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

export interface BuildResult {
  stream: number;
  function: number;
  payload: number[];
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

export const SECS2_FORMATS = [
  { name: 'List', code: 0x00, hasChildren: true, hasValue: false },
  { name: 'Binary', code: 0x08, hasChildren: false, hasValue: true },
  { name: 'Boolean', code: 0x0C, hasChildren: false, hasValue: true },
  { name: 'U1', code: 0x1C, hasChildren: false, hasValue: true },
  { name: 'U2', code: 0x18, hasChildren: false, hasValue: true },
  { name: 'U4', code: 0x14, hasChildren: false, hasValue: true },
  { name: 'U8', code: 0x20, hasChildren: false, hasValue: true },
  { name: 'I1', code: 0x2C, hasChildren: false, hasValue: true },
  { name: 'I2', code: 0x28, hasChildren: false, hasValue: true },
  { name: 'I4', code: 0x24, hasChildren: false, hasValue: true },
  { name: 'I8', code: 0x30, hasChildren: false, hasValue: true },
  { name: 'F4', code: 0x34, hasChildren: false, hasValue: true },
  { name: 'F8', code: 0x38, hasChildren: false, hasValue: true },
  { name: 'ASCII', code: 0x40, hasChildren: false, hasValue: true },
  { name: 'JIS-8', code: 0x44, hasChildren: false, hasValue: true },
] as const;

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
      buildAndEncode: (stream: number, functionCode: number, node: Secs2Node) => Promise<{ data?: BuildResult; error?: string }>;
      sendS2F41: (node: Secs2Node) => Promise<{ data?: HsmsMessage; error?: string }>;
      sendS7F3: (node: Secs2Node) => Promise<{ data?: HsmsMessage; error?: string }>;
      onConnectionChange: (callback: (status: ConnectionStatus) => void) => void;
      onMessage: (callback: (message: HsmsMessage) => void) => void;
      onError: (callback: (error: string) => void) => void;
      removeListeners: (channel: string) => void;
    };
  }
}
