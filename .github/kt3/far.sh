# far.sh DISPLAY cases
n=$1; sed 's/vimt4.py/far.py/' /tmp/kt/go4.sh > /tmp/kt/gofar$n.sh; timeout 280 bash /tmp/kt/gofar$n.sh $n $2 > /tmp/log/far$n.txt 2>&1
