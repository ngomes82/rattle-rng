// Check the JDK implementation directly. Each method consumes one position,
// so use four independent copies of the same seeded cursor.
import java.nio.ByteBuffer;
import java.nio.ByteOrder;
import java.util.SplittableRandom;

class Crosscheck {
    private static SplittableRandom stream(long at, boolean split) {
        var root = new SplittableRandom(at);
        return split ? root.split() : root;
    }

    public static void main(String[] args) {
        boolean split = args.length == 1 && args[0].equals("split");
        ByteBuffer buffer = ByteBuffer.allocate(65536 * 24).order(ByteOrder.nativeOrder());
        for (long j = 0; j < 16; j++) {
            long seed = 0xc000003400000001L * j;
            long base = split ? 0L : 0x80000000ffff8000L * j;
            long at = seed + base * 0x9e3779b97f4a7c15L;
            var a = stream(at, split);
            var b = stream(at, split);
            var c = stream(at, split);
            var d = stream(at, split);
            buffer.clear();
            for (int i = 0; i < 65536; i++) {
                buffer.putInt(a.nextInt()).putLong(b.nextLong());
                buffer.putFloat(c.nextFloat()).putDouble(d.nextDouble());
            }
            System.out.write(buffer.array(), 0, buffer.position());
        }
    }
}
