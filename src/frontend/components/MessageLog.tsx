import React from 'react';
import type { HsmsMessage } from '../types';
import './MessageLog.css';

interface Props {
  messages: HsmsMessage[];
}

function formatStreamFunction(stream: number, functionCode: number): string {
  return `S${stream}F${functionCode}`;
}

function getSTypeLabel(sType: number): string {
  const labels: Record<number, string> = {
    1: 'Select.req',
    2: 'Select.rsp',
    3: 'Deselect.req',
    4: 'Deselect.rsp',
    5: 'Linktest.req',
    6: 'Linktest.rsp',
    7: 'Reject',
    9: 'Separate',
  };
  return labels[sType] || `S-Type ${sType}`;
}

export function MessageLog({ messages }: Props) {
  return (
    <div className="message-log">
      <div className="log-header">
        <h3>Message Log</h3>
        <span className="message-count">{messages.length} messages</span>
      </div>
      <div className="log-table-header">
        <span className="col-dir">Dir</span>
        <span className="col-msg">Message</span>
        <span className="col-sys">System Bytes</span>
        <span className="col-payload">Payload</span>
      </div>
      <div className="log-body">
        {messages.length === 0 && (
          <div className="log-empty">No messages. Connect to a device to begin.</div>
        )}
        {messages.map((msg, idx) => (
          <div
            key={`${msg.system_bytes}-${idx}`}
            className={`log-row ${msg.direction === 'RECV' ? 'row-recv' : 'row-send'}`}
            onClick={() => {
              if (msg.decoded && window.secsGem) {
              }
            }}
          >
            <span className={`col-dir dir-${msg.direction.toLowerCase()}`}>
              {msg.direction === 'RECV' ? '\u2190' : '\u2192'}
            </span>
            <span className="col-msg">
              {msg.s_type > 0
                ? getSTypeLabel(msg.s_type)
                : formatStreamFunction(msg.stream, msg.function)}
            </span>
            <span className="col-sys">{msg.system_bytes}</span>
            <span className="col-payload">
              {msg.payload_hex.length > 32
                ? msg.payload_hex.substring(0, 32) + '...'
                : msg.payload_hex || '\u2014'}
            </span>
          </div>
        ))}
      </div>
    </div>
  );
}
