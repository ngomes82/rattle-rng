// Check the JDK implementation directly. Each method consumes one position,
// so use four independent copies of the same seeded cursor.
import java.nio.ByteBuffer;
import java.nio.ByteOrder;
import java.util.SplittableRandom;

class Crosscheck {
    public static void main(String[] args) {
        ByteBuffer buffer = ByteBuffer.allocate(65536 * 24).order(ByteOrder.nativeOrder());
        for (long j = 0; j < 16; j++) {
            long seed = 0xc000003400000001L * j;
            long base = 0x80000000ffff8000L * j;
            long at = seed + base * 0x9e3779b97f4a7c15L;
            var a = new SplittableRandom(at);
            var b = new SplittableRandom(at);
            var c = new SplittableRandom(at);
            var d = new SplittableRandom(at);
            buffer.clear();
            for (int i = 0; i < 65536; i++) {
                buffer.putInt(a.nextInt()).putLong(b.nextLong());
                buffer.putFloat(c.nextFloat()).putDouble(d.nextDouble());
            }
            System.out.write(buffer.array(), 0, buffer.position());
        }
    }
}
