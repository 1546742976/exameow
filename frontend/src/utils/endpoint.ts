export function normalizeEndpoint(raw: string): string {
  let u = raw.trim().replace(/\/+$/, '')
  u = u.replace(/\/chat\/completions$/i, '')
  return u.replace(/\/+$/, '')
}

export function withV1Suffix(endpoint: string): string | null {
  if (/\/v\d+$/i.test(endpoint)) return null
  return `${endpoint}/v1`
}

export function isLocalEndpoint(value: string): boolean {
  try {
    const url = new URL(value)
    return (url.protocol === 'http:' || url.protocol === 'https:')
      && (url.hostname === 'localhost' || url.hostname === '[::1]' || /^127\.\d+\.\d+\.\d+$/.test(url.hostname))
      && !url.username && !url.password && !url.search && !url.hash
  } catch {
    return false
  }
}
