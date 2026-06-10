import { useState, useCallback, useEffect, useRef } from 'react';
import type { HsmsConfig, ConnectionStatus, HsmsMessage, Secs2Node, BuildResult } from '../types';

const DEFAULT_CONFIG: HsmsConfig = {
  host: '127.0.0.1',
  port: 5000,
  deviceId: 0,
  t3TimeoutMs: 45000,
  t5TimeoutMs: 10000,
  t6TimeoutMs: 5000,
  t7TimeoutMs: 10000,
  t8TimeoutMs: 60000,
  linktestIntervalMs: 30000,
};

export function useHsmsBridge() {
  const [connectionStatus, setConnectionStatus] = useState<ConnectionStatus>({
    state: 'NOT_CONNECTED',
    session_id: 0,
    peer_ip: '',
    peer_port: 0,
    connected_since: null,
    last_linktest: null,
    messages_sent: 0,
    messages_received: 0,
  });
  const [config, setConfig] = useState<HsmsConfig>(DEFAULT_CONFIG);
  const [messages, setMessages] = useState<HsmsMessage[]>([]);
  const [selectedMessage, setSelectedMessage] = useState<Secs2Node | null>(null);
  const [error, setError] = useState<string | null>(null);
  const messagesRef = useRef<HsmsMessage[]>([]);

  useEffect(() => {
    const api = window.secsGem;
    if (!api) return;

    api.onConnectionChange((status) => {
      setConnectionStatus(status);
    });

    api.onMessage((message) => {
      setMessages((prev) => {
        const next = [message, ...prev].slice(0, 500);
        messagesRef.current = next;
        return next;
      });
    });

    api.onError((err) => {
      setError(err);
      setTimeout(() => setError(null), 5000);
    });

    return () => {
      api.removeListeners('hsms:connectionChange');
      api.removeListeners('hsms:message');
      api.removeListeners('hsms:error');
    };
  }, []);

  const connect = useCallback(async () => {
    const api = window.secsGem;
    if (!api) return;
    setError(null);
    const result = await api.connect({
      host: config.host,
      port: config.port,
      deviceId: config.deviceId,
      t3TimeoutMs: config.t3TimeoutMs,
      t5TimeoutMs: config.t5TimeoutMs,
      t6TimeoutMs: config.t6TimeoutMs,
      t7TimeoutMs: config.t7TimeoutMs,
      t8TimeoutMs: config.t8TimeoutMs,
      linktestIntervalMs: config.linktestIntervalMs,
    });
    if (result.error) {
      setError(result.error);
    } else if (result.data) {
      setConnectionStatus(result.data);
    }
  }, [config]);

  const disconnect = useCallback(async () => {
    const api = window.secsGem;
    if (!api) return;
    const result = await api.disconnect();
    if (result.error) {
      setError(result.error);
    }
  }, []);

  const updateConfig = useCallback((updates: Partial<HsmsConfig>) => {
    setConfig((prev) => ({ ...prev, ...updates }));
  }, []);

  const selectMessage = useCallback((node: Secs2Node | null) => {
    setSelectedMessage(node);
  }, []);

  const encodeSecs2 = useCallback(async (node: Secs2Node): Promise<number[] | null> => {
    const api = window.secsGem;
    if (!api) return null;
    const result = await api.encodeSecs2(node);
    if (result.error) {
      setError(result.error);
      return null;
    }
    return result.data ?? null;
  }, []);

  const buildAndEncode = useCallback(async (stream: number, functionCode: number, node: Secs2Node): Promise<BuildResult | null> => {
    const api = window.secsGem;
    if (!api) return null;
    const result = await api.buildAndEncode(stream, functionCode, node);
    if (result.error) {
      setError(result.error);
      return null;
    }
    return result.data ?? null;
  }, []);

  const sendS2F41 = useCallback(async (node: Secs2Node): Promise<HsmsMessage | null> => {
    const api = window.secsGem;
    if (!api) return null;
    setError(null);
    const result = await api.sendS2F41(node);
    if (result.error) {
      setError(result.error);
      return null;
    }
    return result.data ?? null;
  }, []);

  const sendS7F3 = useCallback(async (node: Secs2Node): Promise<HsmsMessage | null> => {
    const api = window.secsGem;
    if (!api) return null;
    setError(null);
    const result = await api.sendS7F3(node);
    if (result.error) {
      setError(result.error);
      return null;
    }
    return result.data ?? null;
  }, []);

  return {
    connectionStatus,
    config,
    messages,
    selectedMessage,
    error,
    connect,
    disconnect,
    updateConfig,
    selectMessage,
    encodeSecs2,
    buildAndEncode,
    sendS2F41,
    sendS7F3,
  };
}
