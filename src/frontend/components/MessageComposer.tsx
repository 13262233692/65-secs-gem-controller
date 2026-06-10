import React, { useState, useCallback } from 'react';
import type { Secs2Node } from '../types';
import { SECS2_FORMATS } from '../types';
import './MessageComposer.css';

interface Props {
  onSendS2F41: (node: Secs2Node) => Promise<unknown>;
  onSendS7F3: (node: Secs2Node) => Promise<unknown>;
  onEncode: (node: Secs2Node) => Promise<number[] | null>;
  onBuildAndEncode: (stream: number, functionCode: number, node: Secs2Node) => Promise<unknown>;
  connected: boolean;
}

const PRESET_TEMPLATES: Record<string, { stream: number; function: number; tree: Secs2Node }> = {
  'S2F41-PP-SELECT': {
    stream: 2,
    function: 41,
    tree: {
      format: 'List',
      format_code: 0x00,
      value: null,
      children: [
        { format: 'U4', format_code: 0x14, value: '1', children: null, raw_hex: '', byte_length: 1 },
        { format: 'ASCII', format_code: 0x40, value: 'PP-SELECT', children: null, raw_hex: '', byte_length: 0 },
        { format: 'List', format_code: 0x00, value: null, children: [
          { format: 'ASCII', format_code: 0x40, value: '', children: null, raw_hex: '', byte_length: 0 },
        ], raw_hex: '', byte_length: 1 },
      ],
      raw_hex: '',
      byte_length: 3,
    },
  },
  'S7F3-RECIPE-DOWNLOAD': {
    stream: 7,
    function: 3,
    tree: {
      format: 'List',
      format_code: 0x00,
      value: null,
      children: [
        { format: 'ASCII', format_code: 0x40, value: '', children: null, raw_hex: '', byte_length: 0 },
        { format: 'Binary', format_code: 0x08, value: '', children: null, raw_hex: '', byte_length: 0 },
      ],
      raw_hex: '',
      byte_length: 2,
    },
  },
  'S2F41-REMOTE-CMD': {
    stream: 2,
    function: 41,
    tree: {
      format: 'List',
      format_code: 0x00,
      value: null,
      children: [
        { format: 'U4', format_code: 0x14, value: '1', children: null, raw_hex: '', byte_length: 1 },
        { format: 'ASCII', format_code: 0x40, value: 'REMOTE', children: null, raw_hex: '', byte_length: 0 },
        { format: 'List', format_code: 0x00, value: null, children: [
          { format: 'ASCII', format_code: 0x40, value: '', children: null, raw_hex: '', byte_length: 0 },
          { format: 'U2', format_code: 0x18, value: '0', children: null, raw_hex: '', byte_length: 1 },
        ], raw_hex: '', byte_length: 2 },
      ],
      raw_hex: '',
      byte_length: 3,
    },
  },
};

function createEmptyNode(formatName: string): Secs2Node {
  const fmt = SECS2_FORMATS.find((f) => f.name === formatName);
  return {
    format: formatName,
    format_code: fmt?.code ?? 0x00,
    value: fmt?.hasValue ? '' : null,
    children: formatName === 'List' ? [] : null,
    raw_hex: '',
    byte_length: 0,
  };
}

function updateNodeInTree(root: Secs2Node, path: number[], updater: (node: Secs2Node) => Secs2Node): Secs2Node {
  if (path.length === 0) return updater(root);
  const [head, ...tail] = path;
  const newChildren = root.children ? root.children.map((c, i) => (i === head ? updateNodeInTree(c, tail, updater) : c)) : root.children;
  return { ...root, children: newChildren, byte_length: newChildren ? newChildren.length : root.byte_length };
}

function removeNodeInTree(root: Secs2Node, path: number[]): Secs2Node {
  if (path.length === 0) return root;
  if (path.length === 1) {
    const newChildren = root.children?.filter((_, i) => i !== path[0]) ?? null;
    return { ...root, children: newChildren, byte_length: newChildren?.length ?? root.byte_length };
  }
  const [head, ...tail] = path;
  const newChildren = root.children?.map((c, i) => (i === head ? removeNodeInTree(c, tail) : c)) ?? null;
  return { ...root, children: newChildren, byte_length: newChildren?.length ?? root.byte_length };
}

function NodeEditor({ node, path, onChange, onRemove, depth }: {
  node: Secs2Node;
  path: number[];
  onChange: (path: number[], newNode: Secs2Node) => void;
  onRemove: (path: number[]) => void;
  depth: number;
}) {
  const isList = node.format === 'List';
  const fmtDef = SECS2_FORMATS.find((f) => f.name === node.format);
  const [addChildFormat, setAddChildFormat] = useState('U4');

  const handleFormatChange = useCallback((newFormatName: string) => {
    const newFmt = SECS2_FORMATS.find((f) => f.name === newFormatName);
    if (!newFmt) return;
    const newNode: Secs2Node = {
      format: newFormatName,
      format_code: newFmt.code,
      value: newFmt.hasValue ? '' : null,
      children: newFormatName === 'List' ? [] : null,
      raw_hex: '',
      byte_length: 0,
    };
    onChange(path, newNode);
  }, [path, onChange]);

  const handleValueChange = useCallback((newValue: string) => {
    onChange(path, { ...node, value: newValue });
  }, [path, node, onChange]);

  const handleChildChange = useCallback((childPath: number[], newChild: Secs2Node) => {
    const newRoot = updateNodeInTree(node, childPath.slice(path.length), (_n) => newChild);
    onChange(path, newRoot);
  }, [path, node, onChange]);

  const handleChildRemove = useCallback((childPath: number[]) => {
    const newRoot = removeNodeInTree(node, childPath.slice(path.length));
    onChange(path, newRoot);
  }, [path, node, onChange]);

  const handleAddChild = useCallback(() => {
    const newChild = createEmptyNode(addChildFormat);
    const newChildren = [...(node.children ?? []), newChild];
    onChange(path, { ...node, children: newChildren, byte_length: newChildren.length });
  }, [path, node, addChildFormat, onChange]);

  const placeholderHint = node.format === 'Binary'
    ? '0xFF 0xAA (space-separated hex)'
    : node.format === 'Boolean'
    ? 'true,false,0,1'
    : node.format.startsWith('U') || node.format.startsWith('I')
    ? '1,2,3 (comma-separated)'
    : node.format.startsWith('F')
    ? '3.14,2.71'
    : '';

  return (
    <div className="node-editor" style={{ marginLeft: depth * 16 }}>
      <div className="node-row">
        {depth > 0 && (
          <button className="btn-icon btn-remove" onClick={() => onRemove(path)} title="Remove">
            ×
          </button>
        )}
        <select
          className="format-select"
          value={node.format}
          onChange={(e) => handleFormatChange(e.target.value)}
        >
          {SECS2_FORMATS.map((f) => (
            <option key={f.name} value={f.name}>{f.name}</option>
          ))}
        </select>
        <span className="format-code-badge">0x{node.format_code.toString(16).toUpperCase().padStart(2, '0')}</span>
        {fmtDef?.hasValue && (
          <input
            className="value-input"
            type="text"
            value={node.value ?? ''}
            onChange={(e) => handleValueChange(e.target.value)}
            placeholder={placeholderHint}
          />
        )}
        {isList && (
          <span className="child-count">[{node.children?.length ?? 0}]</span>
        )}
      </div>
      {isList && (
        <div className="node-children">
          {node.children?.map((child, idx) => (
            <NodeEditor
              key={idx}
              node={child}
              path={[...path, idx]}
              onChange={handleChildChange}
              onRemove={handleChildRemove}
              depth={depth + 1}
            />
          ))}
          <div className="add-child-row">
            <select
              className="format-select format-select-sm"
              value={addChildFormat}
              onChange={(e) => setAddChildFormat(e.target.value)}
            >
              {SECS2_FORMATS.map((f) => (
                <option key={f.name} value={f.name}>{f.name}</option>
              ))}
            </select>
            <button className="btn-icon btn-add" onClick={handleAddChild} title="Add child">
              +
            </button>
          </div>
        </div>
      )}
    </div>
  );
}

export function MessageComposer({ onSendS2F41, onSendS7F3, onEncode, onBuildAndEncode, connected }: Props) {
  const [stream, setStream] = useState(2);
  const [functionCode, setFunctionCode] = useState(41);
  const [tree, setTree] = useState<Secs2Node>(createEmptyNode('List'));
  const [encodedHex, setEncodedHex] = useState<string | null>(null);
  const [sending, setSending] = useState(false);
  const [error, setError] = useState<string | null>(null);

  const handleTreeChange = useCallback((_path: number[], newNode: Secs2Node) => {
    setTree(newNode);
    setEncodedHex(null);
    setError(null);
  }, []);

  const handleLoadTemplate = useCallback((key: string) => {
    const tmpl = PRESET_TEMPLATES[key];
    if (!tmpl) return;
    setStream(tmpl.stream);
    setFunctionCode(tmpl.function);
    setTree(JSON.parse(JSON.stringify(tmpl.tree)));
    setEncodedHex(null);
    setError(null);
  }, []);

  const handleEncode = useCallback(async () => {
    setError(null);
    try {
      const result = await onEncode(tree);
      if (result) {
        setEncodedHex(result.map((b) => b.toString(16).toUpperCase().padStart(2, '0')).join(' '));
      } else {
        setError('Encoding failed');
      }
    } catch (e: any) {
      setError(e.message ?? 'Encoding failed');
    }
  }, [tree, onEncode]);

  const handleBuildAndSend = useCallback(async () => {
    if (!connected) {
      setError('Not connected');
      return;
    }
    setError(null);
    setSending(true);
    try {
      await onBuildAndEncode(stream, functionCode, tree);
    } catch (e: any) {
      setError(e.message ?? 'Send failed');
    } finally {
      setSending(false);
    }
  }, [tree, stream, functionCode, connected, onBuildAndEncode]);

  const handleQuickS2F41 = useCallback(async () => {
    if (!connected) {
      setError('Not connected');
      return;
    }
    setError(null);
    setSending(true);
    try {
      await onSendS2F41(tree);
    } catch (e: any) {
      setError(e.message ?? 'Send S2F41 failed');
    } finally {
      setSending(false);
    }
  }, [tree, connected, onSendS2F41]);

  const handleQuickS7F3 = useCallback(async () => {
    if (!connected) {
      setError('Not connected');
      return;
    }
    setError(null);
    setSending(true);
    try {
      await onSendS7F3(tree);
    } catch (e: any) {
      setError(e.message ?? 'Send S7F3 failed');
    } finally {
      setSending(false);
    }
  }, [tree, connected, onSendS7F3]);

  return (
    <div className="message-composer">
      <div className="composer-header">
        <h3>Message Composer</h3>
        <div className="template-buttons">
          {Object.keys(PRESET_TEMPLATES).map((key) => (
            <button key={key} className="btn-template" onClick={() => handleLoadTemplate(key)}>
              {key}
            </button>
          ))}
        </div>
      </div>

      <div className="composer-stream-row">
        <label>S{stream}F{functionCode}</label>
        <input
          type="number"
          className="stream-input"
          value={stream}
          min={1}
          max={127}
          onChange={(e) => setStream(Number(e.target.value))}
        />
        <input
          type="number"
          className="stream-input"
          value={functionCode}
          min={1}
          max={255}
          onChange={(e) => setFunctionCode(Number(e.target.value))}
        />
      </div>

      <div className="composer-tree">
        <NodeEditor
          node={tree}
          path={[]}
          onChange={handleTreeChange}
          onRemove={() => {}}
          depth={0}
        />
      </div>

      <div className="composer-actions">
        <button className="btn-action btn-encode" onClick={handleEncode}>
          Encode Preview
        </button>
        <button
          className="btn-action btn-send"
          onClick={handleBuildAndSend}
          disabled={!connected || sending}
        >
          {sending ? 'Sending...' : `Send S${stream}F${functionCode}`}
        </button>
        <button
          className="btn-action btn-quick-s2f41"
          onClick={handleQuickS2F41}
          disabled={!connected || sending}
        >
          S2F41
        </button>
        <button
          className="btn-action btn-quick-s7f3"
          onClick={handleQuickS7F3}
          disabled={!connected || sending}
        >
          S7F3
        </button>
      </div>

      {encodedHex && (
        <div className="encoded-preview">
          <label>Encoded Hex:</label>
          <code>{encodedHex}</code>
        </div>
      )}

      {error && (
        <div className="composer-error">
          {error}
        </div>
      )}
    </div>
  );
}
