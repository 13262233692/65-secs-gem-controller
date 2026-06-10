import React, { useCallback } from 'react';
import type { ConnectionStatus, HsmsConfig } from '../types';
import './ConnectionPanel.css';

interface Props {
  status: ConnectionStatus;
  config: HsmsConfig;
  onConnect: () => void;
  onDisconnect: () => void;
  onConfigChange: (updates: Partial<HsmsConfig>) => void;
}

const STATE_LABELS: Record<string, { label: string; color: string }> = {
  NOT_CONNECTED: { label: 'Not Connected', color: '#ef4444' },
  TCP_CONNECTED: { label: 'TCP Connected', color: '#f59e0b' },
  SELECTING: { label: 'Selecting...', color: '#f59e0b' },
  SELECTED: { label: 'Selected', color: '#10b981' },
  DISCONNECTING: { label: 'Disconnecting...', color: '#f59e0b' },
};

export function ConnectionPanel({ status, config, onConnect, onDisconnect, onConfigChange }: Props) {
  const stateInfo = STATE_LABELS[status.state] || { label: status.state, color: '#94a3b8' };
  const isConnected = status.state !== 'NOT_CONNECTED' && status.state !== 'DISCONNECTING';

  const handleFieldChange = useCallback(
    (field: keyof HsmsConfig, value: string | number) => {
      onConfigChange({ [field]: value });
    },
    [onConfigChange]
  );

  return (
    <div className="connection-panel">
      <div className="panel-section">
        <h3 className="section-title">Connection Status</h3>
        <div className="status-indicator">
          <span className="status-dot" style={{ backgroundColor: stateInfo.color }} />
          <span className="status-label" style={{ color: stateInfo.color }}>
            {stateInfo.label}
          </span>
        </div>
        {status.connected_since && (
          <div className="status-detail">
            <span className="detail-label">Since</span>
            <span className="detail-value">{status.connected_since}</span>
          </div>
        )}
        <div className="stats-row">
          <div className="stat">
            <span className="stat-value">{status.messages_sent}</span>
            <span className="stat-label">Sent</span>
          </div>
          <div className="stat">
            <span className="stat-value">{status.messages_received}</span>
            <span className="stat-label">Recv</span>
          </div>
        </div>
      </div>

      <div className="panel-section">
        <h3 className="section-title">Target Device</h3>
        <div className="form-field">
          <label>Host IP</label>
          <input
            type="text"
            value={config.host}
            onChange={(e) => handleFieldChange('host', e.target.value)}
            disabled={isConnected}
            className="field-input"
          />
        </div>
        <div className="form-field">
          <label>Port</label>
          <input
            type="number"
            value={config.port}
            onChange={(e) => handleFieldChange('port', parseInt(e.target.value, 10) || 0)}
            disabled={isConnected}
            className="field-input"
          />
        </div>
        <div className="form-field">
          <label>Device ID</label>
          <input
            type="number"
            value={config.deviceId}
            onChange={(e) => handleFieldChange('deviceId', parseInt(e.target.value, 10) || 0)}
            disabled={isConnected}
            className="field-input"
          />
        </div>
      </div>

      <div className="panel-section">
        <h3 className="section-title">Timeouts (ms)</h3>
        <div className="timeout-grid">
          {(['t3TimeoutMs', 't5TimeoutMs', 't6TimeoutMs', 't7TimeoutMs', 't8TimeoutMs'] as const).map((key) => (
            <div className="timeout-field" key={key}>
              <label>{key.replace('TimeoutMs', '').toUpperCase()}</label>
              <input
                type="number"
                value={config[key]}
                onChange={(e) => handleFieldChange(key, parseInt(e.target.value, 10) || 0)}
                disabled={isConnected}
                className="field-input-sm"
              />
            </div>
          ))}
        </div>
      </div>

      <div className="panel-section actions">
        {isConnected ? (
          <button className="btn btn-danger" onClick={onDisconnect}>
            Disconnect
          </button>
        ) : (
          <button className="btn btn-primary" onClick={onConnect}>
            Connect
          </button>
        )}
      </div>

      {isConnected && (
        <div className="panel-section">
          <h3 className="section-title">Quick Commands</h3>
          <div className="action-buttons">
            <button className="btn btn-sm" onClick={() => window.secsGem?.sendLinktest()}>
              Linktest
            </button>
            <button className="btn btn-sm" onClick={() => window.secsGem?.sendS1F1()}>
              S1F1
            </button>
            <button className="btn btn-sm" onClick={() => window.secsGem?.sendS1F13()}>
              S1F13
            </button>
            <button className="btn btn-sm" onClick={() => window.secsGem?.sendS1F17()}>
              S1F17
            </button>
          </div>
        </div>
      )}
    </div>
  );
}
