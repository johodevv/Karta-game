# bash yig.sh <audio.wav> <out.mp4>
cd /tmp/claude-0/s/120285752750/scratchpad/film
ffmpeg -hide_banner -loglevel error -y -framerate 30 -i kadr/%05d.jpg -i "$1" -frames:v 1005 -af "loudnorm=I=-14:TP=-1.2:LRA=9,aresample=48000" -vf "scale=in_range=full:out_range=tv:out_color_matrix=bt709,format=yuv420p" -c:v libx264 -preset medium -crf 20 -maxrate 9M -bufsize 14M -profile:v high -level 4.2 -colorspace bt709 -color_primaries bt709 -color_trc bt709 -c:a aac -b:a 256k -shortest -movflags +faststart "$2"
ffprobe -hide_banner "$2" 2>&1 | grep -E "Duration|Stream"; ls -la "$2"
