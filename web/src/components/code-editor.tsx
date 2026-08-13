import CodeMirror from '@uiw/react-codemirror'
import { EditorView } from '@codemirror/view'
import { StreamLanguage } from '@codemirror/language'
import { lua } from '@codemirror/legacy-modes/mode/lua'
import { useUIStore } from '@/stores/ui'

const luaLang = StreamLanguage.define(lua)

const darkTheme = EditorView.theme(
  {
    '&': {
      backgroundColor: 'transparent',
      color: '#e4e7eb',
      fontSize: '13px',
      height: '100%',
    },
    '&.cm-editor.cm-focused': {
      outline: 'none',
    },
    '.cm-scroller': {
      fontFamily: "'IBM Plex Mono', 'JetBrains Mono', monospace",
      overflow: 'auto',
    },
    '.cm-content': {
      caretColor: '#00e676',
      padding: '12px 0',
    },
    '.cm-gutters': {
      backgroundColor: 'transparent',
      color: '#5c6578',
      border: 'none',
    },
    '.cm-activeLineGutter': {
      backgroundColor: 'transparent',
      color: '#8b95a7',
    },
    '.cm-activeLine': {
      backgroundColor: 'rgba(255, 255, 255, 0.03)',
    },
    '.cm-cursor': {
      borderLeftColor: '#00e676',
    },
    '.cm-selectionBackground, ::selection': {
      backgroundColor: 'rgba(0, 230, 118, 0.15)',
    },
    '&.cm-focused .cm-selectionBackground': {
      backgroundColor: 'rgba(0, 230, 118, 0.15)',
    },
    '.cm-comment': { color: '#5c6578', fontStyle: 'italic' },
    '.cm-keyword': { color: '#c792ea' },
    '.cm-string': { color: '#c3e88d' },
    '.cm-number': { color: '#f78c6c' },
    '.cm-variable': { color: '#e4e7eb' },
    '.cm-variableName': { color: '#82aaff' },
    '.cm-def': { color: '#82aaff' },
    '.cm-operator': { color: '#89ddff' },
    '.cm-property': { color: '#80cbc4' },
    '.cm-punctuation': { color: '#8b95a7' },
  },
  { dark: true }
)

const lightTheme = EditorView.theme(
  {
    '&': { backgroundColor: 'transparent', color: '#172033', fontSize: '13px', height: '100%' },
    '&.cm-editor.cm-focused': { outline: 'none' },
    '.cm-scroller': { fontFamily: "'IBM Plex Mono', 'JetBrains Mono', monospace", overflow: 'auto' },
    '.cm-content': { caretColor: '#079455', padding: '12px 0' },
    '.cm-gutters': { backgroundColor: 'transparent', color: '#718096', border: 'none' },
    '.cm-activeLineGutter': { backgroundColor: 'transparent', color: '#4d5a70' },
    '.cm-activeLine': { backgroundColor: 'rgba(7, 148, 85, 0.05)' },
    '.cm-cursor': { borderLeftColor: '#079455' },
    '.cm-selectionBackground, ::selection': { backgroundColor: 'rgba(7, 148, 85, 0.15)' },
    '&.cm-focused .cm-selectionBackground': { backgroundColor: 'rgba(7, 148, 85, 0.15)' },
    '.cm-comment': { color: '#718096', fontStyle: 'italic' },
    '.cm-keyword': { color: '#8b3db8' },
    '.cm-string': { color: '#397b22' },
    '.cm-number': { color: '#b45309' },
    '.cm-variable': { color: '#172033' },
    '.cm-variableName': { color: '#235fb2' },
    '.cm-def': { color: '#235fb2' },
    '.cm-operator': { color: '#087f8c' },
    '.cm-property': { color: '#087f6e' },
    '.cm-punctuation': { color: '#4d5a70' },
  },
  { dark: false },
)

interface CodeEditorProps {
  value: string
  onChange?: (value: string) => void
  readOnly?: boolean
  className?: string
}

export function CodeEditor({ value, onChange, readOnly, className }: CodeEditorProps) {
  const theme = useUIStore((state) => state.theme)

  return (
    <CodeMirror
      value={value}
      onChange={onChange}
      extensions={[luaLang, EditorView.lineWrapping]}
      theme={theme === 'dark' ? darkTheme : lightTheme}
      readOnly={readOnly}
      className={className}
      height="100%"
      style={{ height: '100%' }}
      basicSetup={{
        lineNumbers: true,
        highlightActiveLine: true,
        highlightActiveLineGutter: true,
        foldGutter: false,
        autocompletion: false,
        searchKeymap: false,
      }}
    />
  )
}
