#!/usr/bin/env python3
"""Android VectorDrawable -> SVG (enough for design-review rendering)."""
import re, sys, math

def acol(c):
    c = c.lstrip('#')
    if len(c) == 8:  # AARRGGBB -> #RRGGBBAA
        return '#' + c[2:] + c[0:2]
    return '#' + c

def esc(t):
    return t.replace('&', '&amp;').replace('<', '&lt;')

def main(src, dst):
    xml = open(src, encoding='utf-8').read()
    vw = re.search(r'android:viewportWidth="([\d.]+)"', xml).group(1)
    vh = re.search(r'android:viewportHeight="([\d.]+)"', xml).group(1)

    out, defs = [], []
    ids = [0]

    toks = re.findall(r'<group[^>]*>|</group>|<path[^>]*?/>|<path[^>]*?>|<clip-path[^>]*?/>|<aapt:attr[^>]*>|<gradient[^>]*>|<item[^>]*?/>|</gradient>|</aapt:attr>|<vector[^>]*>|</vector>', xml, re.S)

    stack = []  # each entry: number of clip <g> wrappers opened inside that group
    cur_path = None
    cur_grad = None

    def transform_of(tag):
        p = lambda a: (re.search(r'android:%s="([-\d.]+)"' % a, tag) or [None, None])[1]
        tx, ty = p('translateX'), p('translateY')
        rx = p('rotation')
        sx, sy = p('scaleX'), p('scaleY')
        cx, cy = p('centerX'), p('centerY')
        parts = []
        if tx or ty: parts.append('translate(%s %s)' % (tx or 0, ty or 0))
        if rx: parts.append('rotate(%s %s %s)' % (rx, cx or 0, cy or 0))
        if sx or sy: parts.append('scale(%s %s)' % (sx or 1, sy or 1))
        return ' '.join(parts)

    for t in toks:
        if t.startswith('<vector'):
            out.append('<svg xmlns="http://www.w3.org/2000/svg" width="%s" height="%s" viewBox="0 0 %s %s">' % (vw, vh, vw, vh))
        elif t == '</vector>':
            out.append('<defs>%s</defs></svg>' % ''.join(defs))
        elif t.startswith('<group'):
            gid = 'g%d' % ids[0]; ids[0] += 1
            tr = transform_of(t)
            out.append('<g%s id="%s">' % ((' transform="%s"' % tr) if tr else '', gid))
            stack.append(0)
        elif t == '</group>':
            n = stack.pop() if stack else 0
            out.append('</g>' * (1 + n))
        elif t.startswith('<clip-path'):
            d = re.search(r'android:pathData="([^"]*)"', t).group(1)
            cid = 'c%d' % ids[0]; ids[0] += 1
            defs.append('<clipPath id="%s"><path d="%s"/></clipPath>' % (cid, esc(d)))
            out.append('<g clip-path="url(#%s)">' % cid)
            if stack: stack[-1] += 1
        elif t.startswith('<path'):
            selfclose = re.search(r'/>\s*$', t)
            d = re.search(r'android:pathData="([^"]*)"', t).group(1)
            fill = re.search(r'android:fillColor="([#\w]+)"', t)
            stroke = re.search(r'android:strokeColor="([#\w]+)"', t)
            sw = re.search(r'android:strokeWidth="([\d.]+)"', t)
            attrs = ['d="%s"' % esc(d)]
            if fill: attrs.append('fill="%s"' % acol(fill.group(1)))
            if stroke:
                attrs.append('stroke="%s" stroke-width="%s"' % (acol(stroke.group(1)), sw.group(1) if sw else 1))
            cur_path = '<path %s' % ' '.join(attrs)
            if selfclose:
                out.append(cur_path + '/>')
                cur_path = None
        elif t == '</path>':
            if cur_path:
                out.append(cur_path + '/>')
                cur_path = None
        elif t.startswith('<gradient'):
            cur_grad = {'items': [], 'attrs': t}
        elif t.startswith('<item'):
            off = re.search(r'android:offset="([\d.]+)"', t).group(1)
            col = re.search(r'android:color="([#\w]+)"', t).group(1)
            cur_grad['items'].append((off, acol(col)))
        elif t == '</gradient>':
            g = cur_grad
            if g and cur_path:
                cx = float((re.search(r'android:centerX="([-\d.]+)"', g['attrs']) or [None, 0])[1] or 0)
                cy = float((re.search(r'android:centerY="([-\d.]+)"', g['attrs']) or [None, 0])[1] or 0)
                stops = g['items']
                def colat(f):
                    for i in range(len(stops) - 1):
                        o1, c1 = stops[i]; o2, c2 = stops[i + 1]
                        o1, o2 = float(o1), float(o2)
                        if o1 <= f <= o2:
                            k = 0 if o2 == o1 else (f - o1) / (o2 - o1)
                            c1 = c1.lstrip('#'); c2 = c2.lstrip('#')
                            return '#%02X%02X%02X' % tuple(
                                round(int(c1[j:j+2], 16) * (1 - k) + int(c2[j:j+2], 16) * k) for j in (0, 2, 4))
                    return '#000000'
                r, n, wedges = 1.0, 64, []
                for i in range(n):
                    a1 = 2 * math.pi * (i / n) - math.pi / 2
                    a2 = 2 * math.pi * ((i + 1) / n) - math.pi / 2
                    x1, y1 = cx + r * math.cos(a1), cy + r * math.sin(a1)
                    x2, y2 = cx + r * math.cos(a2), cy + r * math.sin(a2)
                    wedges.append('<path d="M %f %f L %f %f A %f %f 0 0 1 %f %f Z" fill="%s"/>' % (
                        cx, cy, x1, y1, r, r, x2, y2, colat((i + 0.5) / n)))
                out.append('<g>%s</g>' % ''.join(wedges))
                cur_path = None
            cur_grad = None

    svg = '\n'.join(out)
    open(dst, 'w', encoding='utf-8').write(svg)
    print('wrote', dst, len(svg))

if __name__ == '__main__':
    main(sys.argv[1], sys.argv[2])
