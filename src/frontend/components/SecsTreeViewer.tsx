import React, { useState, useCallback } from 'react';
import type { Secs2Node } from '../types';
import './SecsTreeViewer.css';

interface Props {
  data: Secs2Node;
}

const FORMAT_COLORS: Record<string, string> = {
  List: '#3b82f6',
  ASCII: '#10b981',
  'JIS-8': '#10b981',
  Binary: '#f59e0b',
  Boolean: '#f59e0b',
  U1: '#a78bfa',
  U2: '#a78bfa',
  U4: '#a78bfa',
  U8: '#a78bfa',
  I1: '#f472b6',
  I2: '#f472b6',
  I4: '#f472b6',
  I8: '#f472b6',
  F4: '#fb923c',
  F8: '#fb923c',
};

function TreeNode({ node, depth }: { node: Secs2Node; depth: number }) {
  const [expanded, setExpanded] = useState(depth < 2);
  const isList = node.format === 'List';
  const hasChildren = isList && node.children && node.children.length > 0;
  const color = FORMAT_COLORS[node.format] || '#94a3b8';

  const toggle = useCallback(() => {
    if (hasChildren) {
      setExpanded((prev) => !prev);
    }
  }, [hasChildren]);

  return (
    <div className="tree-node" style={{ paddingLeft: depth * 20 }}>
      <div className="tree-row" onClick={toggle}>
        {hasChildren ? (
          <span className={`tree-toggle ${expanded ? 'expanded' : ''}`}>{'\u25B6'}</span>
        ) : (
          <span className="tree-toggle-spacer" />
        )}
        <span className="tree-badge" style={{ backgroundColor: color + '22', color }}>
          {node.format}
        </span>
        <span className="tree-format-code">0x{node.format_code.toString(16).toUpperCase().padStart(2, '0')}</span>
        {node.value !== null && (
          <span className="tree-value">{node.value}</span>
        )}
        {isList && (
          <span className="tree-count">[{node.byte_length}]</span>
        )}
        <span className="tree-hex" title={node.raw_hex}>
          {node.raw_hex.length > 20 ? node.raw_hex.substring(0, 20) + '...' : node.raw_hex}
        </span>
      </div>
      {expanded && hasChildren && (
        <div className="tree-children">
          {node.children!.map((child, idx) => (
            <TreeNode key={idx} node={child} depth={depth + 1} />
          ))}
        </div>
      )}
    </div>
  );
}

export function SecsTreeViewer({ data }: Props) {
  return (
    <div className="secs-tree-viewer">
      <div className="tree-header">
        <h3>SECS-II Decoded Tree</h3>
      </div>
      <div className="tree-content">
        <TreeNode node={data} depth={0} />
      </div>
    </div>
  );
}
