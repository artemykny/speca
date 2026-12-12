import { checklist, proposal } from './model'
import text from '../../../docs/changes.md?raw'

const inputs = import.meta.glob('../proposals/*.json', { eager: true, import: 'default' })
const documents = import.meta.glob('../../../docs/{specification,product}/**/*.md', {
  eager: true, query: '?raw', import: 'default',
})
export const sources = Object.fromEntries(Object.entries(documents).map(([path, text]) =>
  [path.slice('../../../'.length), text.replaceAll('\r\n', '\n')]))
export const items = await Promise.all(checklist(text).map(item =>
  proposal(item, inputs['../proposals/' + item.id + '.json'], sources)))
