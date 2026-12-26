import http.server,json,os,sys
N=sys.argv[1]
class H(http.server.SimpleHTTPRequestHandler):
    def do_POST(s):
        d=s.rfile.read(int(s.headers['content-length']));n='/tmp/s%d'%id(s)
        open(n,'wb').write(d);os.replace(n,f'/tmp/state{N}.json');s.send_response(204);s.end_headers()
    def log_message(s,*a):pass
os.chdir('/tmp/kt/web');http.server.ThreadingHTTPServer(('127.0.0.1',8000+int(N)),H).serve_forever()
